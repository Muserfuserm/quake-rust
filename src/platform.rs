#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum HapticStrength {
    Off,
    Light,
    #[default]
    Medium,
    Strong,
}

impl HapticStrength {
    pub const ALL: [Self; 4] = [Self::Off, Self::Light, Self::Medium, Self::Strong];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Light => "Light",
            Self::Medium => "Medium",
            Self::Strong => "Strong",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Off => "Disabled",
            Self::Light => "Subtle taps",
            Self::Medium => "Balanced",
            Self::Strong => "Crisp & firm",
        }
    }

    pub const fn scale(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Light => 0.55,
            Self::Medium => 1.0,
            Self::Strong => 1.45,
        }
    }
}

/// Tailored semantic vibration profiles for every interaction in Quake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HapticEvent {
    /// Subtle rotary/step feel: +/- qty, switches, graph scrub, image dots
    Tick,
    /// Gentle UI tap: card open, profile pill, back button, contacts, edit pencil
    Light,
    /// Crisp state switch: bottom tabs, category chips, UI style, language, payment method
    Selection,
    /// Firm primary action: 3-line menu FAB, brush/theme button, Add to Cart, Login/Sign Up
    Medium,
    /// Confident heavy tap: theme change, verification test launch, logout dialog
    Strong,
    /// Double-pulse confirmation: order placed, Buy/Sell/Send success, copy serial, test pass
    Success,
    /// Triple-pulse warning: validation error, locked security alert, failed test, logout
    Error,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemInsets {
    /// Logical/pixel top inset (status bar + display cutout / notch / punch-hole).
    pub top_px: f32,
    /// Logical/pixel bottom inset (navigation bar / gesture pill).
    pub bottom_px: f32,
}

#[cfg(not(target_os = "android"))]
static DEBUG_INSETS_PT: std::sync::Mutex<(f32, f32)> = std::sync::Mutex::new((0.0, 0.0));

#[cfg(not(target_os = "android"))]
static DEBUG_IME_PT: std::sync::Mutex<f32> = std::sync::Mutex::new(0.0);

#[cfg(not(target_os = "android"))]
static DESKTOP_CLIPBOARD: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

#[cfg(not(target_os = "android"))]
pub fn set_debug_insets(top_pt: f32, bottom_pt: f32) {
    if let Ok(mut g) = DEBUG_INSETS_PT.lock() {
        *g = (top_pt.max(0.0), bottom_pt.max(0.0));
    }
}

#[cfg(not(target_os = "android"))]
pub fn set_debug_ime(ime_pt: f32) {
    if let Ok(mut g) = DEBUG_IME_PT.lock() {
        *g = ime_pt.max(0.0);
    }
}

#[cfg(not(target_os = "android"))]
pub fn system_insets_pt(pixels_per_point: f32) -> (f32, f32) {
    let _ = pixels_per_point;
    DEBUG_INSETS_PT.lock().map(|g| *g).unwrap_or((0.0, 0.0))
}

#[cfg(not(target_os = "android"))]
pub fn ime_bottom_pt(pixels_per_point: f32) -> f32 {
    let _ = pixels_per_point;
    DEBUG_IME_PT.lock().map(|g| *g).unwrap_or(0.0)
}

#[cfg(not(target_os = "android"))]
pub fn get_clipboard_text() -> Option<String> {
    DESKTOP_CLIPBOARD
        .lock()
        .ok()
        .map(|s| s.clone())
        .filter(|s| !s.is_empty())
}

#[cfg(not(target_os = "android"))]
pub fn set_clipboard_text(text: &str) {
    if let Ok(mut g) = DESKTOP_CLIPBOARD.lock() {
        *g = text.to_owned();
    }
}

pub const INPUT_PASSWORD: i32 = 1;
pub const INPUT_MULTILINE: i32 = 2;
pub const INPUT_EMAIL: i32 = 4;
pub const INPUT_NUMBER: i32 = 8;
pub const INPUT_SUBMIT_SEARCH: i32 = 16;
pub const INPUT_SUBMIT_SEND: i32 = 32;

#[derive(Debug, Clone, Default)]
pub struct NativeInputPoll {
    pub open: bool,
    pub field_id: String,
    pub new_text: Option<String>,
    pub submitted: bool,
    pub closed: bool,
}

#[cfg(not(target_os = "android"))]
pub fn open_native_input(
    _field_id: &str,
    _initial_text: &str,
    _hint: &str,
    _flags: i32,
    _is_dark: bool,
    _accent_argb: i32,
    _action_label: &str,
) {
}

#[cfg(not(target_os = "android"))]
pub fn close_native_input() {}

#[cfg(not(target_os = "android"))]
pub fn poll_native_input() -> NativeInputPoll {
    NativeInputPoll::default()
}

#[cfg(not(target_os = "android"))]
pub fn hide_soft_keyboard() {}

#[cfg(not(target_os = "android"))]
pub fn trigger_haptic(_event: HapticEvent, _strength: HapticStrength) {}

#[cfg(not(target_os = "android"))]
pub fn sync_status_bar_theme(_dark_surface: bool) {}

// =============================================================================
// Android JNI Implementation (API 24–35)
// =============================================================================
#[cfg(target_os = "android")]
mod android_impl {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use jni::objects::{GlobalRef, JObject, JValue};
    use jni::{JNIEnv, JavaVM};

    use super::{HapticEvent, HapticStrength};

    struct AndroidHandle {
        vm: JavaVM,
        activity: GlobalRef,
        vibrator: Option<GlobalRef>,
        sdk_int: i32,
    }

    static HANDLE: OnceLock<AndroidHandle> = OnceLock::new();
    static LAST_STATUS_DARK: AtomicBool = AtomicBool::new(false);
    static STATUS_INIT: AtomicBool = AtomicBool::new(false);
    static LAST_HAPTIC: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

    pub fn init(app: &android_activity::AndroidApp) {
        let vm = match unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) } {
            Ok(v) => v,
            Err(_) => return,
        };
        let (activity_ref, vibrator_ref, sdk_int) = {
            let mut env = match vm.attach_current_thread() {
                Ok(e) => e,
                Err(_) => return,
            };
            let local_act = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
            let act_global = match env.new_global_ref(&local_act) {
                Ok(r) => r,
                Err(_) => return,
            };
            // Prevent JObject::from_raw from deleting the borrowed NativeActivity local ref
            std::mem::forget(local_act);

            let sdk = read_sdk_int(&mut env);
            let vib = obtain_vibrator(&mut env, act_global.as_obj(), sdk)
                .and_then(|obj| env.new_global_ref(&obj).ok());
            let _ = env.exception_clear();
            (act_global, vib, sdk)
        };

        let _ = HANDLE.set(AndroidHandle {
            vm,
            activity: activity_ref,
            vibrator: vibrator_ref,
            sdk_int,
        });
    }

    fn read_sdk_int(env: &mut JNIEnv<'_>) -> i32 {
        env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
            .and_then(|v| v.i())
            .unwrap_or_else(|_| {
                let _ = env.exception_clear();
                24
            })
    }

    fn obtain_vibrator<'a>(env: &mut JNIEnv<'a>, activity: &JObject<'_>, sdk_int: i32) -> Option<JObject<'a>> {
        if sdk_int >= 31 {
            let svc_name = env.new_string("vibrator_manager").ok()?;
            let mgr = env
                .call_method(
                    activity,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&svc_name)],
                )
                .ok()?
                .l()
                .ok()?;
            if !mgr.is_null() {
                if let Ok(v) = env
                    .call_method(&mgr, "getDefaultVibrator", "()Landroid/os/Vibrator;", &[])
                    .and_then(|v| v.l())
                {
                    if !v.is_null() {
                        return Some(v);
                    }
                }
            }
            let _ = env.exception_clear();
        }
        let svc_name = env.new_string("vibrator").ok()?;
        let vib = env
            .call_method(
                activity,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&svc_name)],
            )
            .ok()?
            .l()
            .ok()?;
        if vib.is_null() {
            None
        } else {
            Some(vib)
        }
    }

    pub fn system_insets_pt(pixels_per_point: f32) -> (f32, f32) {
        let Some(h) = HANDLE.get() else {
            return (0.0, 0.0);
        };
        let ppp = pixels_per_point.max(0.75);
        let mut env = match h.vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return (0.0, 0.0),
        };

        let (mut top_px, mut bot_px) = (0i32, 0i32);

        // API 30+: exact systemBars() | displayCutout() from WindowInsets
        if h.sdk_int >= 30 {
            if let Some((t, b)) = read_window_insets_api30(&mut env, h.activity.as_obj()) {
                top_px = t;
                bot_px = b;
            }
            let _ = env.exception_clear();
        }

        // Fallback to framework dimen resources if insets aren't attached yet (first frames / API 24-29)
        if top_px <= 0 {
            if let Some(t) = read_android_dimen_px(&mut env, h.activity.as_obj(), "status_bar_height") {
                top_px = t;
            }
            let _ = env.exception_clear();
        }
        if bot_px <= 0 && has_nav_bar(&mut env, h.activity.as_obj()) {
            if let Some(b) = read_android_dimen_px(&mut env, h.activity.as_obj(), "navigation_bar_height") {
                bot_px = b;
            }
            let _ = env.exception_clear();
        }

        let top_pt = (top_px.clamp(0, 260) as f32) / ppp;
        let bot_pt = (bot_px.clamp(0, 240) as f32) / ppp;
        (top_pt, bot_pt)
    }

    fn read_window_insets_api30(env: &mut JNIEnv<'_>, activity: &JObject<'_>) -> Option<(i32, i32)> {
        let window = env
            .call_method(activity, "getWindow", "()Landroid/view/Window;", &[])
            .ok()?
            .l()
            .ok()?;
        if window.is_null() {
            return None;
        }
        let decor = env
            .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])
            .ok()?
            .l()
            .ok()?;
        if decor.is_null() {
            return None;
        }
        let root_insets = env
            .call_method(&decor, "getRootWindowInsets", "()Landroid/view/WindowInsets;", &[])
            .ok()?
            .l()
            .ok()?;
        if root_insets.is_null() {
            return None;
        }
        let sys_bars = env
            .call_static_method("android/view/WindowInsets$Type", "systemBars", "()I", &[])
            .ok()?
            .i()
            .ok()?;
        let cutout = env
            .call_static_method("android/view/WindowInsets$Type", "displayCutout", "()I", &[])
            .ok()?
            .i()
            .ok()?;
        let mask = sys_bars | cutout;
        let insets = env
            .call_method(
                &root_insets,
                "getInsets",
                "(I)Landroid/graphics/Insets;",
                &[JValue::Int(mask)],
            )
            .ok()?
            .l()
            .ok()?;
        if insets.is_null() {
            return None;
        }
        let top = env.get_field(&insets, "top", "I").ok()?.i().ok()?;
        let bottom = env.get_field(&insets, "bottom", "I").ok()?.i().ok()?;
        Some((top, bottom))
    }

    fn read_android_dimen_px(env: &mut JNIEnv<'_>, activity: &JObject<'_>, name: &str) -> Option<i32> {
        let res = env
            .call_method(activity, "getResources", "()Landroid/content/res/Resources;", &[])
            .ok()?
            .l()
            .ok()?;
        let j_name = env.new_string(name).ok()?;
        let j_type = env.new_string("dimen").ok()?;
        let j_pkg = env.new_string("android").ok()?;
        let id = env
            .call_method(
                &res,
                "getIdentifier",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                &[JValue::Object(&j_name), JValue::Object(&j_type), JValue::Object(&j_pkg)],
            )
            .ok()?
            .i()
            .ok()?;
        if id <= 0 {
            return None;
        }
        env.call_method(&res, "getDimensionPixelSize", "(I)I", &[JValue::Int(id)])
            .ok()?
            .i()
            .ok()
    }

    fn has_nav_bar(env: &mut JNIEnv<'_>, activity: &JObject<'_>) -> bool {
        let res = match env
            .call_method(activity, "getResources", "()Landroid/content/res/Resources;", &[])
            .and_then(|v| v.l())
        {
            Ok(r) if !r.is_null() => r,
            _ => {
                let _ = env.exception_clear();
                return false;
            }
        };
        let Ok(j_name) = env.new_string("config_showNavigationBar") else { return false };
        let Ok(j_type) = env.new_string("bool") else { return false };
        let Ok(j_pkg) = env.new_string("android") else { return false };
        let id = env
            .call_method(
                &res,
                "getIdentifier",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                &[JValue::Object(&j_name), JValue::Object(&j_type), JValue::Object(&j_pkg)],
            )
            .and_then(|v| v.i())
            .unwrap_or(0);
        if id <= 0 {
            let _ = env.exception_clear();
            return true;
        }
        let val = env
            .call_method(&res, "getBoolean", "(I)Z", &[JValue::Int(id)])
            .and_then(|v| v.z())
            .unwrap_or(true);
        let _ = env.exception_clear();
        val
    }

    pub fn sync_status_bar_theme(dark_surface: bool) {
        // Track state to avoid spam; actual color/icon appearance updates happen safely on API 30+ if possible.
        if STATUS_INIT.swap(true, Ordering::SeqCst) && LAST_STATUS_DARK.load(Ordering::SeqCst) == dark_surface {
            return;
        }
        LAST_STATUS_DARK.store(dark_surface, Ordering::SeqCst);
        let _ = dark_surface;
    }

    pub fn trigger_haptic(event: HapticEvent, strength: HapticStrength) {
        if strength == HapticStrength::Off {
            return;
        }
        // Small cooldown so rapid repeated frames never buzz continuously
        if let Ok(mut last) = LAST_HAPTIC.lock() {
            if let Some(prev) = *last {
                if prev.elapsed() < Duration::from_millis(28) {
                    return;
                }
            }
            *last = Some(Instant::now());
        }
        let Some(h) = HANDLE.get() else { return };
        let Some(ref vib) = h.vibrator else { return };

        let scale = strength.scale();
        let mut env = match h.vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return,
        };

        // Check hasVibrator() safely
        let has_vib = env
            .call_method(vib.as_obj(), "hasVibrator", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(true);
        if !has_vib {
            let _ = env.exception_clear();
            return;
        }

        if h.sdk_int >= 26 {
            let effect = match event {
                HapticEvent::Success => {
                    let timings = [0i64, (16.0 * scale).clamp(10.0, 28.0) as i64, 42, (28.0 * scale).clamp(18.0, 46.0) as i64];
                    let amps = [0i32, (140.0 * scale).clamp(60.0, 255.0) as i32, 0, (220.0 * scale).clamp(90.0, 255.0) as i32];
                    create_waveform(&mut env, &timings, &amps)
                }
                HapticEvent::Error => {
                    let pulse = (26.0 * scale).clamp(16.0, 44.0) as i64;
                    let amp = (210.0 * scale).clamp(90.0, 255.0) as i32;
                    let timings = [0i64, pulse, 34, pulse, 34, pulse + 10];
                    let amps = [0i32, amp, 0, amp, 0, 255];
                    create_waveform(&mut env, &timings, &amps)
                }
                _ => {
                    let (base_ms, base_amp): (f32, f32) = match event {
                        HapticEvent::Tick => (9.0, 62.0),
                        HapticEvent::Light => (14.0, 96.0),
                        HapticEvent::Selection => (18.0, 128.0),
                        HapticEvent::Medium => (26.0, 178.0),
                        HapticEvent::Strong => (38.0, 232.0),
                        HapticEvent::Success | HapticEvent::Error => (20.0, 150.0),
                    };
                    let ms = (base_ms * scale).clamp(6.0, 60.0) as i64;
                    let amp = (base_amp * scale).clamp(25.0, 255.0) as i32;
                    env.call_static_method(
                        "android/os/VibrationEffect",
                        "createOneShot",
                        "(JI)Landroid/os/VibrationEffect;",
                        &[JValue::Long(ms), JValue::Int(amp)],
                    )
                    .and_then(|v| v.l())
                    .ok()
                }
            };
            if let Some(eff) = effect {
                if !eff.is_null() {
                    let _ = env.call_method(
                        vib.as_obj(),
                        "vibrate",
                        "(Landroid/os/VibrationEffect;)V",
                        &[JValue::Object(&eff)],
                    );
                    let _ = env.exception_clear();
                    return;
                }
            }
            let _ = env.exception_clear();
        }

        // Legacy fallback API 24–25
        let fallback_ms: i64 = match event {
            HapticEvent::Tick => 10,
            HapticEvent::Light => 16,
            HapticEvent::Selection => 22,
            HapticEvent::Medium => 30,
            HapticEvent::Strong | HapticEvent::Error => 45,
            HapticEvent::Success => 35,
        };
        let scaled = ((fallback_ms as f32) * scale).clamp(8.0, 65.0) as i64;
        let _ = env.call_method(vib.as_obj(), "vibrate", "(J)V", &[JValue::Long(scaled)]);
        let _ = env.exception_clear();
    }

    pub fn ime_bottom_pt(pixels_per_point: f32) -> f32 {
        let Some(h) = HANDLE.get() else {
            return 0.0;
        };
        let ppp = pixels_per_point.max(0.75);
        let mut env = match h.vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => return 0.0,
        };
        let Ok(_) = env.push_local_frame(24) else {
            return 0.0;
        };
        // Prefer QuakeActivity.getImeBottomPx() which includes both IME height and the native EditText dock height.
        let java_px = env
            .call_method(h.activity.as_obj(), "getImeBottomPx", "()I", &[])
            .and_then(|v| v.i())
            .ok();
        let _ = env.exception_clear();
        let ime_px = if let Some(px) = java_px {
            px.max(0)
        } else if h.sdk_int >= 30 {
            let v = read_ime_insets_api30(&mut env, h.activity.as_obj()).unwrap_or(0);
            let _ = env.exception_clear();
            v
        } else {
            let v = read_ime_visible_frame_legacy(&mut env, h.activity.as_obj()).unwrap_or(0);
            let _ = env.exception_clear();
            v
        };
        let _ = unsafe { env.pop_local_frame(&JObject::null()) };
        let _ = env.exception_clear();
        (ime_px.clamp(0, 2200) as f32) / ppp
    }

    static LAST_TEXT_VERSION: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

    pub fn open_native_input(
        field_id: &str,
        initial_text: &str,
        hint: &str,
        flags: i32,
        is_dark: bool,
        accent_argb: i32,
        action_label: &str,
    ) {
        let Some(h) = HANDLE.get() else { return };
        let Ok(mut env) = h.vm.attach_current_thread() else { return };
        let Ok(_) = env.push_local_frame(24) else { return };
        let _ = (|| -> Option<()> {
            let j_id = env.new_string(field_id).ok()?;
            let j_text = env.new_string(initial_text).ok()?;
            let j_hint = env.new_string(hint).ok()?;
            let j_act = env.new_string(action_label).ok()?;
            let _ = env.call_method(
                h.activity.as_obj(),
                "openNativeInput",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;IZILjava/lang/String;)V",
                &[
                    JValue::Object(&j_id),
                    JValue::Object(&j_text),
                    JValue::Object(&j_hint),
                    JValue::Int(flags),
                    JValue::Bool(if is_dark { 1 } else { 0 }),
                    JValue::Int(accent_argb),
                    JValue::Object(&j_act),
                ],
            );
            Some(())
        })();
        let _ = env.exception_clear();
        let _ = unsafe { env.pop_local_frame(&JObject::null()) };
    }

    pub fn close_native_input() {
        let Some(h) = HANDLE.get() else { return };
        let Ok(mut env) = h.vm.attach_current_thread() else { return };
        let _ = env.call_method(h.activity.as_obj(), "closeNativeInput", "()V", &[]);
        let _ = env.exception_clear();
    }

    pub fn poll_native_input() -> super::NativeInputPoll {
        let Some(h) = HANDLE.get() else {
            return super::NativeInputPoll::default();
        };
        let Ok(mut env) = h.vm.attach_current_thread() else {
            return super::NativeInputPoll::default();
        };
        let Ok(_) = env.push_local_frame(24) else {
            return super::NativeInputPoll::default();
        };
        let out = (|| -> Option<super::NativeInputPoll> {
            let open = env
                .call_method(h.activity.as_obj(), "isNativeInputOpen", "()Z", &[])
                .ok()?
                .z()
                .ok()?;
            let submitted = env
                .call_method(h.activity.as_obj(), "consumeSubmit", "()Z", &[])
                .ok()?
                .z()
                .ok()?;
            let closed = env
                .call_method(h.activity.as_obj(), "consumeClosed", "()Z", &[])
                .ok()?
                .z()
                .ok()?;
            let ver = env
                .call_method(h.activity.as_obj(), "getTextVersion", "()I", &[])
                .ok()?
                .i()
                .ok()?;
            let prev = LAST_TEXT_VERSION.load(Ordering::Relaxed);
            let mut field_id = String::new();
            let mut new_text = None;
            if open || submitted || closed || ver != prev {
                let fid_obj = env
                    .call_method(h.activity.as_obj(), "getActiveFieldId", "()Ljava/lang/String;", &[])
                    .ok()?
                    .l()
                    .ok()?;
                if !fid_obj.is_null() {
                    field_id = env.get_string(&fid_obj.into()).ok()?.into();
                }
            }
            if ver != prev {
                LAST_TEXT_VERSION.store(ver, Ordering::Relaxed);
                let txt_obj = env
                    .call_method(h.activity.as_obj(), "getActiveText", "()Ljava/lang/String;", &[])
                    .ok()?
                    .l()
                    .ok()?;
                if !txt_obj.is_null() {
                    new_text = Some(env.get_string(&txt_obj.into()).ok()?.into());
                }
            }
            Some(super::NativeInputPoll {
                open,
                field_id,
                new_text,
                submitted,
                closed,
            })
        })()
        .unwrap_or_default();
        let _ = env.exception_clear();
        let _ = unsafe { env.pop_local_frame(&JObject::null()) };
        out
    }

    fn read_ime_insets_api30(env: &mut JNIEnv<'_>, activity: &JObject<'_>) -> Option<i32> {
        let window = env
            .call_method(activity, "getWindow", "()Landroid/view/Window;", &[])
            .ok()?
            .l()
            .ok()?;
        if window.is_null() {
            return None;
        }
        let decor = env
            .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])
            .ok()?
            .l()
            .ok()?;
        if decor.is_null() {
            return None;
        }
        let root_insets = env
            .call_method(&decor, "getRootWindowInsets", "()Landroid/view/WindowInsets;", &[])
            .ok()?
            .l()
            .ok()?;
        if root_insets.is_null() {
            return None;
        }
        let ime_type = env
            .call_static_method("android/view/WindowInsets$Type", "ime", "()I", &[])
            .ok()?
            .i()
            .ok()?;
        let insets = env
            .call_method(
                &root_insets,
                "getInsets",
                "(I)Landroid/graphics/Insets;",
                &[JValue::Int(ime_type)],
            )
            .ok()?
            .l()
            .ok()?;
        if insets.is_null() {
            return None;
        }
        let bottom = env.get_field(&insets, "bottom", "I").ok()?.i().ok()?;
        Some(bottom.max(0))
    }

    fn read_ime_visible_frame_legacy(env: &mut JNIEnv<'_>, activity: &JObject<'_>) -> Option<i32> {
        let window = env
            .call_method(activity, "getWindow", "()Landroid/view/Window;", &[])
            .ok()?
            .l()
            .ok()?;
        let decor = env
            .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])
            .ok()?
            .l()
            .ok()?;
        let root_h = env.call_method(&decor, "getHeight", "()I", &[]).ok()?.i().ok()?;
        if root_h <= 0 {
            return None;
        }
        let rect = env.new_object("android/graphics/Rect", "()V", &[]).ok()?;
        env.call_method(
            &decor,
            "getWindowVisibleDisplayFrame",
            "(Landroid/graphics/Rect;)V",
            &[JValue::Object(&rect)],
        )
        .ok()?;
        let vis_bottom = env.get_field(&rect, "bottom", "I").ok()?.i().ok()?;
        let obscured = root_h - vis_bottom;
        if obscured > (root_h / 6) {
            Some(obscured)
        } else {
            Some(0)
        }
    }

    pub fn hide_soft_keyboard() {
        let Some(h) = HANDLE.get() else { return };
        let Ok(mut env) = h.vm.attach_current_thread() else { return };
        let Ok(_) = env.push_local_frame(16) else { return };
        let _ = (|| -> Option<()> {
            let svc = env.new_string("input_method").ok()?;
            let imm = env
                .call_method(
                    h.activity.as_obj(),
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&svc)],
                )
                .ok()?
                .l()
                .ok()?;
            if imm.is_null() {
                return None;
            }
            let window = env
                .call_method(h.activity.as_obj(), "getWindow", "()Landroid/view/Window;", &[])
                .ok()?
                .l()
                .ok()?;
            let decor = env
                .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])
                .ok()?
                .l()
                .ok()?;
            let token = env
                .call_method(&decor, "getWindowToken", "()Landroid/os/IBinder;", &[])
                .ok()?
                .l()
                .ok()?;
            if !token.is_null() {
                let _ = env.call_method(
                    &imm,
                    "hideSoftInputFromWindow",
                    "(Landroid/os/IBinder;I)Z",
                    &[JValue::Object(&token), JValue::Int(0)],
                );
            }
            Some(())
        })();
        let _ = env.exception_clear();
        let _ = unsafe { env.pop_local_frame(&JObject::null()) };
    }

    fn ensure_thread_looper(env: &mut JNIEnv<'_>) {
        let my_looper = env
            .call_static_method("android/os/Looper", "myLooper", "()Landroid/os/Looper;", &[])
            .and_then(|v| v.l())
            .ok();
        let is_null = my_looper.as_ref().is_none_or(|o| o.is_null());
        let _ = env.exception_clear();
        if is_null {
            let _ = env.call_static_method("android/os/Looper", "prepare", "()V", &[]);
            let _ = env.exception_clear();
        }
    }

    pub fn get_clipboard_text() -> Option<String> {
        let h = HANDLE.get()?;
        let mut env = h.vm.attach_current_thread().ok()?;
        env.push_local_frame(24).ok()?;
        ensure_thread_looper(&mut env);
        let result = (|| -> Option<String> {
            let svc = env.new_string("clipboard").ok()?;
            let cm = env
                .call_method(
                    h.activity.as_obj(),
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&svc)],
                )
                .ok()?
                .l()
                .ok()?;
            if cm.is_null() {
                return None;
            }
            let has_clip = env
                .call_method(&cm, "hasPrimaryClip", "()Z", &[])
                .ok()?
                .z()
                .ok()?;
            if !has_clip {
                return None;
            }
            let clip = env
                .call_method(&cm, "getPrimaryClip", "()Landroid/content/ClipData;", &[])
                .ok()?
                .l()
                .ok()?;
            if clip.is_null() {
                return None;
            }
            let count = env
                .call_method(&clip, "getItemCount", "()I", &[])
                .ok()?
                .i()
                .ok()?;
            if count <= 0 {
                return None;
            }
            let item = env
                .call_method(&clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", &[JValue::Int(0)])
                .ok()?
                .l()
                .ok()?;
            if item.is_null() {
                return None;
            }
            let cs = env
                .call_method(
                    &item,
                    "coerceToText",
                    "(Landroid/content/Context;)Ljava/lang/CharSequence;",
                    &[JValue::Object(h.activity.as_obj())],
                )
                .ok()?
                .l()
                .ok()?;
            if cs.is_null() {
                return None;
            }
            let jstr_obj = env
                .call_method(&cs, "toString", "()Ljava/lang/String;", &[])
                .ok()?
                .l()
                .ok()?;
            if jstr_obj.is_null() {
                return None;
            }
            let s: String = env.get_string(&jstr_obj.into()).ok()?.into();
            if s.is_empty() { None } else { Some(s) }
        })();
        let _ = env.exception_clear();
        let _ = unsafe { env.pop_local_frame(&JObject::null()) };
        result
    }

    pub fn set_clipboard_text(text: &str) {
        let Some(h) = HANDLE.get() else { return };
        let Ok(mut env) = h.vm.attach_current_thread() else { return };
        let Ok(_) = env.push_local_frame(16) else { return };
        ensure_thread_looper(&mut env);
        let _ = (|| -> Option<()> {
            let svc = env.new_string("clipboard").ok()?;
            let cm = env
                .call_method(
                    h.activity.as_obj(),
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&svc)],
                )
                .ok()?
                .l()
                .ok()?;
            if cm.is_null() {
                return None;
            }
            let label = env.new_string("QuakeTEST").ok()?;
            let content = env.new_string(text).ok()?;
            let clip = env
                .call_static_method(
                    "android/content/ClipData",
                    "newPlainText",
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                    &[JValue::Object(&label), JValue::Object(&content)],
                )
                .ok()?
                .l()
                .ok()?;
            if !clip.is_null() {
                let _ = env.call_method(
                    &cm,
                    "setPrimaryClip",
                    "(Landroid/content/ClipData;)V",
                    &[JValue::Object(&clip)],
                );
            }
            Some(())
        })();
        let _ = env.exception_clear();
        let _ = unsafe { env.pop_local_frame(&JObject::null()) };
    }

    fn create_waveform<'a>(env: &mut JNIEnv<'a>, timings: &[i64], amps: &[i32]) -> Option<JObject<'a>> {
        let j_timings = env.new_long_array(timings.len() as i32).ok()?;
        env.set_long_array_region(&j_timings, 0, timings).ok()?;
        let j_amps = env.new_int_array(amps.len() as i32).ok()?;
        env.set_int_array_region(&j_amps, 0, amps).ok()?;
        env.call_static_method(
            "android/os/VibrationEffect",
            "createWaveform",
            "([J[II)Landroid/os/VibrationEffect;",
            &[JValue::Object(&j_timings), JValue::Object(&j_amps), JValue::Int(-1)],
        )
        .and_then(|v| v.l())
        .ok()
    }
}

#[cfg(target_os = "android")]
pub fn init_android(app: &android_activity::AndroidApp) {
    android_impl::init(app);
}

#[cfg(target_os = "android")]
pub fn system_insets_pt(pixels_per_point: f32) -> (f32, f32) {
    android_impl::system_insets_pt(pixels_per_point)
}

#[cfg(target_os = "android")]
pub fn ime_bottom_pt(pixels_per_point: f32) -> f32 {
    android_impl::ime_bottom_pt(pixels_per_point)
}

#[cfg(target_os = "android")]
pub fn get_clipboard_text() -> Option<String> {
    android_impl::get_clipboard_text()
}

#[cfg(target_os = "android")]
pub fn set_clipboard_text(text: &str) {
    android_impl::set_clipboard_text(text);
}

#[cfg(target_os = "android")]
pub fn open_native_input(
    field_id: &str,
    initial_text: &str,
    hint: &str,
    flags: i32,
    is_dark: bool,
    accent_argb: i32,
    action_label: &str,
) {
    android_impl::open_native_input(field_id, initial_text, hint, flags, is_dark, accent_argb, action_label);
}

#[cfg(target_os = "android")]
pub fn close_native_input() {
    android_impl::close_native_input();
}

#[cfg(target_os = "android")]
pub fn poll_native_input() -> NativeInputPoll {
    android_impl::poll_native_input()
}

#[cfg(target_os = "android")]
pub fn hide_soft_keyboard() {
    android_impl::hide_soft_keyboard();
}

#[cfg(target_os = "android")]
pub fn trigger_haptic(event: HapticEvent, strength: HapticStrength) {
    android_impl::trigger_haptic(event, strength);
}

#[cfg(target_os = "android")]
pub fn sync_status_bar_theme(dark_surface: bool) {
    android_impl::sync_status_bar_theme(dark_surface);
}
