#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
fn configure_webkit() {
    // MMOVIE_GPU=default | nodmabuf (default behaviour) | x11
    // Phase 0: measure, don't guess — nodmabuf stays the default until
    // the owner reports perf-matrix numbers (docs/QA.md).
    match std::env::var("MMOVIE_GPU").as_deref() {
        Ok("default") => {}
        // SAFETY: first thing in main, before any thread is spawned.
        Ok("x11") => unsafe { std::env::set_var("GDK_BACKEND", "x11") },
        _ => {
            if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
                // SAFETY: first thing in main, before any thread is spawned.
                // Avoids blank WebKitGTK window on Arch + NVIDIA + Wayland.
                unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") }
            }
        }
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    configure_webkit();
    mmovie_lib::run();
}
