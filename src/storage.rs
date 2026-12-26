use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::data::PersistedData;
use crate::formatters::now_millis;

static FILES_DIR: OnceLock<PathBuf> = OnceLock::new();
static CACHE_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn init_dirs(files_dir: PathBuf, cache_dir: PathBuf) {
    let _ = fs::create_dir_all(&files_dir);
    let _ = fs::create_dir_all(&cache_dir);
    let _ = FILES_DIR.set(files_dir);
    let _ = CACHE_DIR.set(cache_dir);
}

pub fn files_dir() -> PathBuf {
    if let Some(dir) = FILES_DIR.get() {
        return dir.clone();
    }
    let fallback = default_base_dir("data");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

pub fn cache_dir() -> PathBuf {
    if let Some(dir) = CACHE_DIR.get() {
        return dir.clone();
    }
    let fallback = default_base_dir("cache");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

fn default_base_dir(sub: &str) -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".quake-test").join(sub);
    }
    std::env::temp_dir().join("quake-test").join(sub)
}

fn state_path() -> PathBuf {
    files_dir().join("quaketest_state.json")
}

pub fn load_state() -> PersistedData {
    let path = state_path();
    let mut data: PersistedData = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    // Enforce locked security alerts invariant on load.
    data.notifications.security_alerts = true;

    if data.device_id.is_empty() {
        let code = now_millis() % 1_679_616; // 36^4
        data.device_id = format!("TEST-{code:04X}");
        save_state(&data);
    }
    data
}

/// Atomic write (write temp file then rename) so a crash never corrupts saved state.
pub fn save_state(data: &PersistedData) {
    let path = state_path();
    let tmp = path.with_extension("json.tmp");
    if let Ok(json) = serde_json::to_string(data) {
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}
