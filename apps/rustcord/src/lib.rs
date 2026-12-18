#![cfg(target_os = "android")]

mod accounts;
mod apex;
mod app;
mod audio;
mod autostart;
mod backdrop;
mod backend;
mod browser_locale;
mod cache;
mod camera;
mod captcha_view;
mod clipboard;
mod dates;
mod decompress;
mod demo;
mod diagnostics;
mod embed_view;
mod emoji;
mod emoji_data;
mod features;
mod games;
mod golive;
mod highlight;
mod hotkey;
mod i18n;
mod invites;
mod login_view;
mod lottie;
mod markdown;
mod media_copy;
#[cfg(feature = "memprof")]
mod memprof;
mod net_images;
mod palette;
mod paths;
mod presence;
mod quest_video;
mod registry;
mod rgb;
mod rpc;
mod saved;
mod sensitive;
mod shortcodes;
mod spellcheck;
mod store;
mod style;
mod svg;
mod system_fonts;
mod theme_files;
mod time_query;
mod translate;
mod tray;
mod ui;
mod updater;
mod video;
mod video_player;
mod voice_call;
mod window_frame;
mod window_place;

use eframe::egui;

#[no_mangle]
pub extern "C" fn android_main(android_app: android_activity::AndroidApp) {
    cache::make_folders_private();
    diagnostics::tune_allocator();
    diagnostics::init();
    diagnostics::idle::start();
    i18n::init();

    let demo = false;
    let backend = backend::Backend::spawn(demo);
    let launch = app::Launch::begin(&backend, demo);

    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        viewport: egui::ViewportBuilder::default().with_title("RustCord"),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "RustCord",
        options,
        Box::new(move |cc| Ok(Box::new(app::RustCord::new(cc, demo, backend, launch)))),
    );
}
