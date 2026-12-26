pub mod ai_agent;
pub mod ai_db;
pub mod ai_service;
pub mod animations;
mod animations_catalog;
pub mod auth;
pub mod data;
pub mod email_service;
pub mod formatters;
pub mod i18n;
pub mod image_loader;
pub mod lang_packs;
pub mod nutrition;
pub mod platform;
pub mod state;
pub mod storage;
pub mod theme;
pub mod ui;

pub fn init_tls() {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    init_tls();
    platform::init_android(&app);

    let files_dir = app
        .internal_data_path()
        .unwrap_or_else(|| std::path::PathBuf::from("/data/user/0/com.quake.test/files"));
    let cache_dir = android_cache_dir(&app).unwrap_or_else(|| files_dir.join("cache"));
    storage::init_dirs(files_dir, cache_dir);

    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "QuakeTEST",
        options,
        Box::new(|cc| Ok(Box::new(ui::QuakeApp::new(cc)))),
    );
}

#[cfg(target_os = "android")]
fn android_cache_dir(app: &android_activity::AndroidApp) -> Option<std::path::PathBuf> {
    use jni::objects::JObject;
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let file_obj = env
        .call_method(&activity, "getCacheDir", "()Ljava/io/File;", &[])
        .ok()?
        .l()
        .ok()?;
    let path_jstr = env
        .call_method(&file_obj, "getAbsolutePath", "()Ljava/lang/String;", &[])
        .ok()?
        .l()
        .ok()?;
    let path_str: String = env.get_string(&path_jstr.into()).ok()?.into();
    Some(std::path::PathBuf::from(path_str))
}
