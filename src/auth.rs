//! Hardened HTTPS Email Authentication client (Firebase Auth Identity Toolkit REST compatible).
//!
//! Security guarantees:
//! - Zero fake/demo OTP codes, zero plaintext password storage, zero bypasses.
//! - Enforces HTTPS-only endpoints (rejects plaintext `http://` URLs).
//! - Validates emails (RFC-style) and strong passwords (8+ chars, upper + lower + digit).
//! - Constant-time byte comparison helper for tokens/state checks.
//! - Exponential brute-force lockout (5 consecutive failures -> 60s -> 120s -> 300s).
//! - Private `0600` POSIX file permissions on session/config files via atomic rename.
//! - Runs network calls on background threads via `mpsc` so the UI never stalls.

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::formatters::now_secs;
use crate::storage::files_dir;

const DEFAULT_IDENTITY_BASE: &str = "https://identitytoolkit.googleapis.com/v1";
const DEFAULT_TOKEN_BASE: &str = "https://securetoken.googleapis.com/v1";
const MAX_FAILS_BEFORE_LOCKOUT: u32 = 5;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthConfig {
    /// Firebase Web API key (optional runtime config; falls back to compile-time `QUAKE_FIREBASE_API_KEY`).
    pub api_key: String,
    /// Optional custom HTTPS Identity-Toolkit-compatible base URL (defaults to Google Identity Toolkit).
    #[serde(default)]
    pub custom_base_url: String,
}

impl AuthConfig {
    pub fn effective_api_key(&self) -> Option<String> {
        let rt = self.api_key.trim();
        if !rt.is_empty() {
            return Some(rt.to_owned());
        }
        if let Some(k) = option_env!("QUAKE_FIREBASE_API_KEY") {
            if !k.trim().is_empty() {
                return Some(k.trim().to_owned());
            }
        }
        None
    }

    pub fn effective_base_url(&self) -> Result<String, &'static str> {
        let candidate = if !self.custom_base_url.trim().is_empty() {
            self.custom_base_url.trim().trim_end_matches('/')
        } else if let Some(b) = option_env!("QUAKE_AUTH_BASE_URL") {
            if !b.trim().is_empty() {
                b.trim().trim_end_matches('/')
            } else {
                DEFAULT_IDENTITY_BASE
            }
        } else {
            DEFAULT_IDENTITY_BASE
        };
        if !candidate.starts_with("https://") {
            return Err("Authentication endpoint must use HTTPS.");
        }
        Ok(candidate.to_owned())
    }

    pub fn is_configured(&self) -> bool {
        self.effective_api_key().is_some() && self.effective_base_url().is_ok()
    }

    pub fn is_builtin_configured(&self) -> bool {
        self.api_key.trim().is_empty()
            && option_env!("QUAKE_FIREBASE_API_KEY").is_some_and(|k| !k.trim().is_empty())
    }

    pub fn effective_project_id(&self) -> Option<String> {
        option_env!("QUAKE_FIREBASE_PROJECT_ID")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    }

    pub fn effective_firestore_db(&self) -> String {
        option_env!("QUAKE_FIRESTORE_DB_ID")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("quake-rust-db")
            .to_owned()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthSession {
    pub local_id: String,
    pub email: String,
    pub display_name: String,
    pub email_verified: bool,
    pub id_token: String,
    pub refresh_token: String,
    pub expires_at_secs: u64,
}

impl AuthSession {
    pub fn is_authenticated(&self) -> bool {
        !self.id_token.is_empty() && !self.email.is_empty()
    }

    pub fn is_expired(&self) -> bool {
        now_secs() >= self.expires_at_secs.saturating_sub(30)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthRateLimiter {
    pub failed_attempts: u32,
    pub lockout_bursts: u32,
    pub locked_until_secs: u64,
}

impl AuthRateLimiter {
    pub fn remaining_lockout_secs(&self, now: u64) -> u64 {
        self.locked_until_secs.saturating_sub(now)
    }

    pub fn is_locked(&self, now: u64) -> bool {
        self.remaining_lockout_secs(now) > 0
    }

    pub fn record_failure(&mut self, now: u64) {
        self.failed_attempts = self.failed_attempts.saturating_add(1);
        if self.failed_attempts >= MAX_FAILS_BEFORE_LOCKOUT {
            self.failed_attempts = 0;
            self.lockout_bursts = self.lockout_bursts.saturating_add(1);
            let penalty = match self.lockout_bursts {
                1 => 60,
                2 => 120,
                _ => 300,
            };
            self.locked_until_secs = now.saturating_add(penalty);
        }
    }

    pub fn record_success(&mut self) {
        self.failed_attempts = 0;
        self.lockout_bursts = 0;
        self.locked_until_secs = 0;
    }
}

#[derive(Debug, Clone)]
pub enum AuthOutcome {
    SignedIn(AuthSession),
    SignedUp { session: AuthSession, verification_sent: bool },
    VerificationSent(String),
    PasswordResetSent(String),
    AccountRefreshed(AuthSession),
    ProfileSynced,
    Error { message: String, counts_as_failure: bool },
}

pub struct PendingAuth {
    pub rx: Receiver<AuthOutcome>,
    pub label: &'static str,
}

/// Constant-time slice equality check (avoids timing side-channels).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Strict RFC-inspired email validation & lowercase normalization.
pub fn validate_email(raw: &str) -> Result<String, &'static str> {
    let email = raw.trim().to_ascii_lowercase();
    if email.is_empty() {
        return Err("Please enter your email address.");
    }
    if email.len() > 254 {
        return Err("Email address is too long.");
    }
    if email.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Email cannot contain spaces or control characters.");
    }
    let mut parts = email.split('@');
    let local = parts.next().unwrap_or("");
    let domain = parts.next().unwrap_or("");
    if parts.next().is_some() || local.is_empty() || domain.is_empty() {
        return Err("Please enter a valid email address.");
    }
    if local.len() > 64 || local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err("Email username format is invalid.");
    }
    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') || domain.contains("..") {
        return Err("Email domain format is invalid.");
    }
    let tld = domain.rsplit('.').next().unwrap_or("");
    if tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("Email domain extension is invalid.");
    }
    if !domain.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
        return Err("Email domain contains invalid characters.");
    }
    Ok(email)
}

/// Enforces strong password policy on registration (8–128 chars, upper + lower + digit).
pub fn validate_password_strong(pw: &str) -> Result<(), &'static str> {
    if pw.len() < 8 {
        return Err("Password must be at least 8 characters long.");
    }
    if pw.len() > 128 {
        return Err("Password must be 128 characters or fewer.");
    }
    let has_upper = pw.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = pw.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = pw.chars().any(|c| c.is_ascii_digit());
    if !has_upper || !has_lower || !has_digit {
        return Err("Use at least one uppercase letter, lowercase letter, and number.");
    }
    Ok(())
}

/// Simple password presence check for sign-in (never reveal policy details during sign-in probes).
pub fn validate_password_login(pw: &str) -> Result<(), &'static str> {
    if pw.is_empty() {
        return Err("Please enter your password.");
    }
    if pw.len() > 128 {
        return Err("Password is too long.");
    }
    Ok(())
}

pub fn password_strength_score(pw: &str) -> (u8, &'static str) {
    let mut score = 0u8;
    if pw.len() >= 8 { score += 1; }
    if pw.len() >= 12 { score += 1; }
    if pw.chars().any(|c| c.is_ascii_uppercase()) && pw.chars().any(|c| c.is_ascii_lowercase()) { score += 1; }
    if pw.chars().any(|c| c.is_ascii_digit()) { score += 1; }
    if pw.chars().any(|c| !c.is_ascii_alphanumeric()) { score += 1; }
    let label = match score {
        0..=1 => "Weak",
        2..=3 => "Fair",
        4 => "Strong",
        _ => "Very Strong",
    };
    (score, label)
}

fn config_path() -> PathBuf {
    files_dir().join("auth_config.json")
}

fn session_path() -> PathBuf {
    files_dir().join("auth_session.json")
}

fn limiter_path() -> PathBuf {
    files_dir().join("auth_limiter.json")
}

fn write_private_atomic(path: &PathBuf, contents: &str) {
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, contents).is_ok() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
        }
        let _ = fs::rename(&tmp, path);
    }
}

pub fn load_config() -> AuthConfig {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(cfg: &AuthConfig) {
    if let Ok(j) = serde_json::to_string(cfg) {
        write_private_atomic(&config_path(), &j);
    }
}

pub fn load_session() -> Option<AuthSession> {
    let sess: AuthSession = fs::read_to_string(session_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())?;
    sess.is_authenticated().then_some(sess)
}

pub fn save_session(sess: &AuthSession) {
    if let Ok(j) = serde_json::to_string(sess) {
        write_private_atomic(&session_path(), &j);
    }
}

pub fn clear_session() {
    let p = session_path();
    // Overwrite before unlink for hygiene (best-effort on flash/OS filesystems).
    if p.exists() {
        let _ = fs::write(&p, "{}");
        let _ = fs::remove_file(&p);
    }
}

pub fn load_limiter() -> AuthRateLimiter {
    fs::read_to_string(limiter_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_limiter(lim: &AuthRateLimiter) {
    if let Ok(j) = serde_json::to_string(lim) {
        write_private_atomic(&limiter_path(), &j);
    }
}

fn http_agent() -> ureq::Agent {
    let cfg = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .http_status_as_error(false)
        .build();
    cfg.into()
}

fn friendly_firebase_error(code: &str) -> String {
    let upper = code.split(':').next().unwrap_or(code).trim();
    match upper {
        "EMAIL_EXISTS" => "An account with this email already exists. Try signing in.".to_owned(),
        "INVALID_LOGIN_CREDENTIALS" | "INVALID_PASSWORD" | "EMAIL_NOT_FOUND" => {
            "Incorrect email or password.".to_owned()
        }
        "USER_DISABLED" => "This account has been disabled.".to_owned(),
        "TOO_MANY_ATTEMPTS_TRY_LATER" => "Too many attempts. Please wait a minute and try again.".to_owned(),
        "WEAK_PASSWORD" => "Password is too weak. Use 8+ chars with upper, lower, and a number.".to_owned(),
        "INVALID_EMAIL" => "Please enter a valid email address.".to_owned(),
        "OPERATION_NOT_ALLOWED" => "Email/Password sign-in is not enabled on your Auth project.".to_owned(),
        "API_KEY_INVALID" => "The configured Auth API key is invalid.".to_owned(),
        "INVALID_ID_TOKEN" | "TOKEN_EXPIRED" => "Session expired. Please sign in again.".to_owned(),
        other if !other.is_empty() => format!("Authentication failed ({other})."),
        _ => "Authentication request failed. Check your connection.".to_owned(),
    }
}

fn post_json(url: &str, body: &serde_json::Value) -> Result<serde_json::Value, (String, bool)> {
    let agent = http_agent();
    let payload = serde_json::to_string(body).map_err(|_| ("Failed to encode request.".to_owned(), false))?;
    let mut resp = agent
        .post(url)
        .header("Content-Type", "application/json")
        .header("User-Agent", "QuakeRust/3.3.1")
        .send(payload.as_bytes())
        .map_err(|e| (format!("Network error: {e}"), false))?;

    let status = resp.status().as_u16();
    let text = resp
        .body_mut()
        .read_to_string()
        .map_err(|_| ("Failed to read server response.".to_owned(), false))?;
    let parsed: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|_| json!({}));

    if (200..300).contains(&status) {
        return Ok(parsed);
    }

    let err_code = parsed
        .pointer("/error/message")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let counts = matches!(
        err_code.split(':').next().unwrap_or(""),
        "INVALID_LOGIN_CREDENTIALS" | "INVALID_PASSWORD" | "EMAIL_NOT_FOUND"
    );
    Err((friendly_firebase_error(err_code), counts))
}

fn lookup_verified_sync(base: &str, api_key: &str, id_token: &str) -> Option<(bool, String)> {
    let url = format!("{base}/accounts:lookup?key={api_key}");
    let body = json!({ "idToken": id_token });
    let val = post_json(&url, &body).ok()?;
    let u = val.pointer("/users/0")?;
    let verified = u.get("emailVerified").and_then(|v| v.as_bool()).unwrap_or(false);
    let name = u.get("displayName").and_then(|v| v.as_str()).unwrap_or("").to_owned();
    Some((verified, name))
}

fn send_verify_sync(base: &str, api_key: &str, id_token: &str) -> Result<(), (String, bool)> {
    let url = format!("{base}/accounts:sendOobCode?key={api_key}");
    let body = json!({ "requestType": "VERIFY_EMAIL", "idToken": id_token });
    post_json(&url, &body).map(|_| ())
}

fn session_from_auth_json(val: &serde_json::Value, fallback_email: &str) -> Result<AuthSession, (String, bool)> {
    let id_token = val.get("idToken").and_then(|v| v.as_str()).unwrap_or("").to_owned();
    let refresh_token = val.get("refreshToken").and_then(|v| v.as_str()).unwrap_or("").to_owned();
    let local_id = val.get("localId").and_then(|v| v.as_str()).unwrap_or("").to_owned();
    let email = val.get("email").and_then(|v| v.as_str()).unwrap_or(fallback_email).to_owned();
    let display_name = val.get("displayName").and_then(|v| v.as_str()).unwrap_or("").to_owned();
    let expires_in = val
        .get("expiresIn")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(3600);
    if id_token.is_empty() {
        return Err(("Server did not return a valid session token.".to_owned(), false));
    }
    Ok(AuthSession {
        local_id,
        email,
        display_name,
        email_verified: false,
        id_token,
        refresh_token,
        expires_at_secs: now_secs().saturating_add(expires_in),
    })
}

pub fn spawn_sign_up(cfg: AuthConfig, email: String, password: String, display_name: String) -> PendingAuth {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let Some(api_key) = cfg.effective_api_key() else {
            let _ = tx.send(AuthOutcome::Error {
                message: "No Auth provider configured yet. Add a Firebase Web API Key first.".to_owned(),
                counts_as_failure: false,
            });
            return;
        };
        let base = match cfg.effective_base_url() {
            Ok(b) => b,
            Err(m) => {
                let _ = tx.send(AuthOutcome::Error { message: m.to_owned(), counts_as_failure: false });
                return;
            }
        };
        let url = format!("{base}/accounts:signUp?key={api_key}");
        let body = json!({
            "email": email,
            "password": password,
            "returnSecureToken": true,
        });
        let outcome = match post_json(&url, &body).and_then(|v| session_from_auth_json(&v, &email)) {
            Ok(mut session) => {
                if !display_name.trim().is_empty() {
                    let upd = format!("{base}/accounts:update?key={api_key}");
                    let _ = post_json(&upd, &json!({
                        "idToken": session.id_token,
                        "displayName": display_name.trim(),
                        "returnSecureToken": false,
                    }));
                    session.display_name = display_name.trim().to_owned();
                }
                let sent = send_verify_sync(&base, &api_key, &session.id_token).is_ok();
                AuthOutcome::SignedUp { session, verification_sent: sent }
            }
            Err((message, counts_as_failure)) => AuthOutcome::Error { message, counts_as_failure },
        };
        let _ = tx.send(outcome);
    });
    PendingAuth { rx, label: "Creating account…" }
}

pub fn spawn_sign_in(cfg: AuthConfig, email: String, password: String) -> PendingAuth {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let Some(api_key) = cfg.effective_api_key() else {
            let _ = tx.send(AuthOutcome::Error {
                message: "No Auth provider configured yet. Add a Firebase Web API Key first.".to_owned(),
                counts_as_failure: false,
            });
            return;
        };
        let base = match cfg.effective_base_url() {
            Ok(b) => b,
            Err(m) => {
                let _ = tx.send(AuthOutcome::Error { message: m.to_owned(), counts_as_failure: false });
                return;
            }
        };
        let url = format!("{base}/accounts:signInWithPassword?key={api_key}");
        let body = json!({
            "email": email,
            "password": password,
            "returnSecureToken": true,
        });
        let outcome = match post_json(&url, &body).and_then(|v| session_from_auth_json(&v, &email)) {
            Ok(mut session) => {
                if let Some((verified, dname)) = lookup_verified_sync(&base, &api_key, &session.id_token) {
                    session.email_verified = verified;
                    if !dname.is_empty() {
                        session.display_name = dname;
                    }
                }
                AuthOutcome::SignedIn(session)
            }
            Err((message, counts_as_failure)) => AuthOutcome::Error { message, counts_as_failure },
        };
        let _ = tx.send(outcome);
    });
    PendingAuth { rx, label: "Signing in…" }
}

pub fn spawn_send_verification(cfg: AuthConfig, id_token: String, email: String) -> PendingAuth {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let Some(api_key) = cfg.effective_api_key() else {
            let _ = tx.send(AuthOutcome::Error {
                message: "Auth provider not configured.".to_owned(),
                counts_as_failure: false,
            });
            return;
        };
        let base = match cfg.effective_base_url() {
            Ok(b) => b,
            Err(m) => {
                let _ = tx.send(AuthOutcome::Error { message: m.to_owned(), counts_as_failure: false });
                return;
            }
        };
        let out = match send_verify_sync(&base, &api_key, &id_token) {
            Ok(()) => AuthOutcome::VerificationSent(email),
            Err((message, counts_as_failure)) => AuthOutcome::Error { message, counts_as_failure },
        };
        let _ = tx.send(out);
    });
    PendingAuth { rx, label: "Sending verification email…" }
}

pub fn spawn_password_reset(cfg: AuthConfig, email: String) -> PendingAuth {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let Some(api_key) = cfg.effective_api_key() else {
            let _ = tx.send(AuthOutcome::Error {
                message: "Auth provider not configured.".to_owned(),
                counts_as_failure: false,
            });
            return;
        };
        let base = match cfg.effective_base_url() {
            Ok(b) => b,
            Err(m) => {
                let _ = tx.send(AuthOutcome::Error { message: m.to_owned(), counts_as_failure: false });
                return;
            }
        };
        let url = format!("{base}/accounts:sendOobCode?key={api_key}");
        let body = json!({ "requestType": "PASSWORD_RESET", "email": email });
        let out = match post_json(&url, &body) {
            Ok(_) => AuthOutcome::PasswordResetSent(email),
            Err((message, counts_as_failure)) => AuthOutcome::Error { message, counts_as_failure },
        };
        let _ = tx.send(out);
    });
    PendingAuth { rx, label: "Sending password reset…" }
}

pub fn spawn_refresh_account(cfg: AuthConfig, mut session: AuthSession) -> PendingAuth {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let Some(api_key) = cfg.effective_api_key() else {
            let _ = tx.send(AuthOutcome::Error {
                message: "Auth provider not configured.".to_owned(),
                counts_as_failure: false,
            });
            return;
        };
        let base = match cfg.effective_base_url() {
            Ok(b) => b,
            Err(m) => {
                let _ = tx.send(AuthOutcome::Error { message: m.to_owned(), counts_as_failure: false });
                return;
            }
        };
        if session.is_expired() && !session.refresh_token.is_empty() {
            let r_url = format!("{DEFAULT_TOKEN_BASE}/token?key={api_key}");
            let r_body = json!({
                "grant_type": "refresh_token",
                "refresh_token": session.refresh_token,
            });
            if let Ok(val) = post_json(&r_url, &r_body) {
                if let Some(tok) = val.get("id_token").and_then(|v| v.as_str()) {
                    session.id_token = tok.to_owned();
                }
                if let Some(rt) = val.get("refresh_token").and_then(|v| v.as_str()) {
                    session.refresh_token = rt.to_owned();
                }
                if let Some(exp) = val.get("expires_in").and_then(|v| v.as_str()).and_then(|s| s.parse::<u64>().ok()) {
                    session.expires_at_secs = now_secs().saturating_add(exp);
                }
            }
        }
        match lookup_verified_sync(&base, &api_key, &session.id_token) {
            Some((verified, dname)) => {
                session.email_verified = verified;
                if !dname.is_empty() {
                    session.display_name = dname;
                }
                let _ = tx.send(AuthOutcome::AccountRefreshed(session));
            }
            None => {
                let _ = tx.send(AuthOutcome::Error {
                    message: "Could not refresh account status. Please try signing in again.".to_owned(),
                    counts_as_failure: false,
                });
            }
        }
    });
    PendingAuth { rx, label: "Checking verification…" }
}

/// Validates a domain-only HTTPS URL (rejects http://, credentials, whitespace, and raw IP hosts),
/// matching the hardened 5/5 Firestore security rules.
pub fn validate_https_domain_url(raw: &str) -> bool {
    let u = raw.trim();
    if u.len() < 10 || u.len() > 1024 || !u.starts_with("https://") {
        return false;
    }
    if u.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let rest = &u["https://".len()..];
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.contains('@') || authority.is_empty() {
        return false;
    }
    let host = authority.split(':').next().unwrap_or("");
    if !host.contains('.') || host.starts_with('.') || host.ends_with('.') || host.contains("..") {
        return false;
    }
    let tld = host.rsplit('.').next().unwrap_or("");
    if tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

#[derive(Debug, Clone)]
pub struct VerifiedPrefsPayload {
    pub is_dark_theme: bool,
    pub selected_design: &'static str,
    pub selected_language: &'static str,
    pub selected_animation: &'static str,
    pub haptic_strength: &'static str,
    pub sticky_product_bar: bool,
    pub scroll_speed: f32,
}

/// Syncs a verified user's profile and UI preferences to Firestore Enterprise (`quake-rust-db`)
/// using server-enforced `REQUEST_TIME` transforms and omitting unset optional fields.
pub fn spawn_sync_verified_profile(
    cfg: AuthConfig,
    mut session: AuthSession,
    display_name: String,
    photo_url: Option<String>,
    delivery_location: String,
    prefs: VerifiedPrefsPayload,
) -> PendingAuth {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        if !session.email_verified {
            let _ = tx.send(AuthOutcome::Error {
                message: "Verify your email address before syncing to cloud.".to_owned(),
                counts_as_failure: false,
            });
            return;
        }
        let Some(project_id) = cfg.effective_project_id() else {
            let _ = tx.send(AuthOutcome::Error {
                message: "Cloud database project is not configured in this build.".to_owned(),
                counts_as_failure: false,
            });
            return;
        };
        let Some(api_key) = cfg.effective_api_key() else {
            let _ = tx.send(AuthOutcome::Error {
                message: "Auth provider not configured.".to_owned(),
                counts_as_failure: false,
            });
            return;
        };
        if session.is_expired() && !session.refresh_token.is_empty() {
            let r_url = format!("{DEFAULT_TOKEN_BASE}/token?key={api_key}");
            let r_body = json!({
                "grant_type": "refresh_token",
                "refresh_token": session.refresh_token,
            });
            if let Ok(val) = post_json(&r_url, &r_body) {
                if let Some(tok) = val.get("id_token").and_then(|v| v.as_str()) {
                    session.id_token = tok.to_owned();
                }
                if let Some(exp) = val.get("expires_in").and_then(|v| v.as_str()).and_then(|s| s.parse::<u64>().ok()) {
                    session.expires_at_secs = now_secs().saturating_add(exp);
                }
            }
        }
        let db = cfg.effective_firestore_db();
        let clean_name: String = display_name.trim().chars().take(80).collect();
        let safe_name = if clean_name.is_empty() { "Member".to_owned() } else { clean_name };

        let mut user_fields = serde_json::Map::new();
        user_fields.insert("uid".to_owned(), json!({ "stringValue": session.local_id }));
        user_fields.insert("displayName".to_owned(), json!({ "stringValue": safe_name }));
        user_fields.insert("email".to_owned(), json!({ "stringValue": session.email }));
        user_fields.insert("role".to_owned(), json!({ "stringValue": "customer" }));
        if let Some(url) = photo_url.as_deref() {
            if validate_https_domain_url(url) {
                user_fields.insert("photoUrl".to_owned(), json!({ "stringValue": url.trim() }));
            }
        }
        let loc_flat: String = delivery_location.replace(['\n', '\r'], " ").trim().chars().take(200).collect();
        if !loc_flat.is_empty() {
            user_fields.insert("deliveryLocation".to_owned(), json!({ "stringValue": loc_flat }));
        }

        let user_doc = format!("projects/{project_id}/databases/{db}/documents/users/{}", session.local_id);
        let pref_doc = format!("{user_doc}/preferences/app");
        let commit_url = format!("https://firestore.googleapis.com/v1/projects/{project_id}/databases/{db}/documents:commit");

        // Commit profile with server-enforced REQUEST_TIME (creates if absent, updates mutable fields cleanly).
        let user_commit = json!({
            "writes": [{
                "update": { "name": user_doc, "fields": user_fields },
                "updateTransforms": [
                    { "fieldPath": "createdAt", "setToServerValue": "REQUEST_TIME" },
                    { "fieldPath": "updatedAt", "setToServerValue": "REQUEST_TIME" }
                ]
            }]
        });

        let agent = http_agent();
        let send_commit = |body: &serde_json::Value| -> Result<(), String> {
            let payload = serde_json::to_string(body).map_err(|_| "Encode failed".to_owned())?;
            let mut resp = agent
                .post(&commit_url)
                .header("Authorization", &format!("Bearer {}", session.id_token))
                .header("Content-Type", "application/json")
                .header("User-Agent", "QuakeRust/3.3.1")
                .send(payload.as_bytes())
                .map_err(|e| format!("Network error: {e}"))?;
            let status = resp.status().as_u16();
            if (200..300).contains(&status) {
                Ok(())
            } else {
                let txt = resp.body_mut().read_to_string().unwrap_or_default();
                Err(format!("Cloud sync rejected ({status}): {}", txt.chars().take(120).collect::<String>()))
            }
        };

        // First write profile (parent doc); on existing profile, update mutable fields only so createdAt stays immutable.
        let mut user_ok = send_commit(&user_commit);
        if user_ok.is_err() {
            let mut update_paths = vec!["displayName"];
            if user_fields.contains_key("photoUrl") {
                update_paths.push("photoUrl");
            }
            if user_fields.contains_key("deliveryLocation") {
                update_paths.push("deliveryLocation");
            }
            let upd_only = json!({
                "writes": [{
                    "update": { "name": user_doc, "fields": user_fields },
                    "updateMask": { "fieldPaths": update_paths },
                    "updateTransforms": [
                        { "fieldPath": "updatedAt", "setToServerValue": "REQUEST_TIME" }
                    ]
                }]
            });
            user_ok = send_commit(&upd_only);
        }
        if let Err(m) = user_ok {
            let _ = tx.send(AuthOutcome::Error { message: m, counts_as_failure: false });
            return;
        }

        let speed = (prefs.scroll_speed.clamp(0.5, 4.0) * 10.0).round() / 10.0;
        let pref_commit = json!({
            "writes": [{
                "update": {
                    "name": pref_doc,
                    "fields": {
                        "uid": { "stringValue": session.local_id },
                        "isDarkTheme": { "booleanValue": prefs.is_dark_theme },
                        "selectedDesign": { "stringValue": prefs.selected_design },
                        "selectedLanguage": { "stringValue": prefs.selected_language },
                        "selectedAnimation": { "stringValue": prefs.selected_animation },
                        "hapticStrength": { "stringValue": prefs.haptic_strength },
                        "stickyProductBar": { "booleanValue": prefs.sticky_product_bar },
                        "scrollSpeed": { "doubleValue": speed as f64 }
                    }
                },
                "updateTransforms": [
                    { "fieldPath": "updatedAt", "setToServerValue": "REQUEST_TIME" }
                ]
            }]
        });
        match send_commit(&pref_commit) {
            Ok(()) => { let _ = tx.send(AuthOutcome::ProfileSynced); }
            Err(m) => { let _ = tx.send(AuthOutcome::Error { message: m, counts_as_failure: false }); }
        }
    });
    PendingAuth { rx, label: "Syncing cloud profile…" }
}
