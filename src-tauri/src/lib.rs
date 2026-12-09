//! Thin Tauri shell. All business logic lives in `mmovie-core`;
//! this crate only converts between Tauri commands and core calls.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default().run(tauri::generate_context!());
    if let Err(err) = result {
        eprintln!("error while running mmovie: {err}");
    }
}
