//! iOS application entry point and sandbox-backed platform services.
//!
//! Xcode links the Rust editor as a static library and calls
//! `rustudio_ios_main` from its UIKit entry point on the main thread. The
//! existing RustudioApp, editor, renderer, Luau runtime and document model
//! are reused unchanged; winit owns the UIKit window and wgpu presents via
//! Metal.
pub mod storage;
pub mod safe_area;
pub mod clipboard;

unsafe extern "C" {
    fn platform_register_scene_delegate();
}

#[global_allocator]
static ALLOC: rustudio_core::profiler::alloc::CountingAlloc =
    rustudio_core::profiler::alloc::CountingAlloc;

/// C entry point used by the iOS application target.
///
/// Must be called on the process main thread: winit's UIKit event loop and
/// window creation are main-thread-only on iOS.
#[unsafe(no_mangle)]
pub extern "C" fn rustudio_ios_main() {
    // winit 0.30 predates UIKit scene launch. Retain our UIKit scene
    // delegate before UIApplication resolves UIApplicationSceneManifest.
    unsafe { platform_register_scene_delegate(); }
    rustudio_core::profiler::alloc::CountingAlloc::mark_installed();
    rustudio_core::profiler::set_build(option_env!("RUSTUDIO_GIT_SHA").unwrap_or(""));
    log::info!(
        "rustudio {} starting (iOS {}, {} build, {})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        if cfg!(debug_assertions) { "debug" } else { "release" },
        std::env::consts::ARCH,
    );

    // iOS supplies a per-application HOME. Keep all settings, caches,
    // recovery files and downloaded Studio content inside the sandbox.
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir());
    let documents = home.join("Documents");
    let library = home.join("Library");
    let caches = library.join("Caches");
    if let Err(error) = std::fs::create_dir_all(&documents) {
        log::error!("could not create the iOS Documents directory at {}: {error}", documents.display());
    }
    if let Err(error) = std::fs::create_dir_all(&caches) {
        log::error!("could not create the iOS cache directory at {}: {error}", caches.display());
    }
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("TMPDIR", &caches);
        std::env::set_var("XDG_CONFIG_HOME", library.join("Preferences"));
        std::env::set_var("XDG_CACHE_HOME", &caches);
        std::env::set_var("XDG_DATA_HOME", &library.join("Application Support"));
    }

    // crate::run performs the shared editor initialization exactly once
    // (diagnostics, crash hooks, Studio hooks/content, settings and Luau).
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(crate::run));
    match result {
        Ok(Ok(())) => log::info!("rustudio iOS editor exited"),
        Ok(Err(error)) => log::error!("rustudio iOS event loop failed: {error}"),
        Err(payload) => {
            let message = payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "<non-string panic payload>".into());
            log::error!("rustudio iOS editor panicked: {message}");
        }
    }
}
