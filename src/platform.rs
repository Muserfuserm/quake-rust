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
pub fn set_debug_insets(top_pt: f32, bottom_pt: f32) {
    if let Ok(mut g) = DEBUG_INSETS_PT.lock() {
        *g = (top_pt.max(0.0), bottom_pt.max(0.0));
    }
}

#[cfg(not(target_os = "android"))]
pub fn system_insets_pt(pixels_per_point: f32) -> (f32, f32) {
    let _ = pixels_per_point;
    DEBUG_INSETS_PT.lock().map(|g| *g).unwrap_or((0.0, 0.0))
}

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
pub fn trigger_haptic(event: HapticEvent, strength: HapticStrength) {
    android_impl::trigger_haptic(event, strength);
}

#[cfg(target_os = "android")]
pub fn sync_status_bar_theme(dark_surface: bool) {
    android_impl::sync_status_bar_theme(dark_surface);
}
