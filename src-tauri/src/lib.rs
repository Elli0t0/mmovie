//! Thin Tauri shell. All business logic lives in `mmovie-core`;
//! this crate only converts between Tauri commands and core calls.

mod commands;
mod state;

use state::AppState;
use std::sync::{Arc, Mutex};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        // Phase 0: MMOVIE_PERF=1 turns on the frontend frame meter
        // (localStorage.perf) — a Tauri window has no address bar for ?perf=1.
        .on_page_load(|window, _payload| {
            if std::env::var("MMOVIE_PERF").as_deref() == Ok("1") {
                let _ = window.eval(
                    "if(localStorage.getItem('perf')!=='1'){localStorage.setItem('perf','1');location.reload()}",
                );
            }
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri::plugin::Builder::<tauri::Wry, ()>::new("mmovie-android")
                .setup(|_app, _api| {
                    #[cfg(target_os = "android")]
                    _api.register_android_plugin("io.github.elli0t0.mmovie", "MmoviePlugin")?;
                    Ok(())
                })
                .build(),
        )
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let conn = mmovie_core::db::open(&data_dir.join("mmovie.db"))
                .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?;
            let state = AppState {
                db: Arc::new(Mutex::new(conn)),
                images_dir: data_dir.join("images"),
            };
            // Fill poster colors for existing titles right away: local
            // JPEG decode only, no network, off the UI thread.
            {
                let db = state.db.clone();
                let images_dir = state.images_dir.clone();
                std::thread::spawn(move || {
                    let images = mmovie_core::images::ImageCache::new(images_dir);
                    {
                        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                        if let Err(e) =
                            mmovie_core::db::queries::repair_missing_years(&conn)
                        {
                            eprintln!("mmovie: year repair failed: {e}");
                        }
                    }
                    match mmovie_core::metadata::backfill_ambient_local(&db, &images) {
                        Ok(n) if n > 0 => eprintln!("mmovie: ambient colors filled for {n} titles"),
                        Ok(_) => {}
                        Err(e) => eprintln!("mmovie: ambient backfill failed: {e}"),
                    }
                });
            }
            // A6: cheap year pass + one heavy repair round at startup
            // (background; no-op without a TMDB token).
            commands::spawn_startup_repair(
                app.handle().clone(),
                &AppState {
                    db: state.db.clone(),
                    images_dir: state.images_dir.clone(),
                },
            );
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_libraries,
            commands::add_library,
            commands::scan_library,
            commands::scan_library_entries,
            commands::list_titles,
            commands::set_title_hidden,
            commands::list_hidden_titles,
            commands::home_feed,
            commands::list_genres,
            commands::list_franchises,
            commands::list_watch_log,
            commands::recap_stats,
            commands::set_watchlist,
            commands::list_watchlist,
            commands::import_letterboxd,
            commands::list_imported,
            commands::delete_imported,
            commands::get_settings,
            commands::set_settings,
            commands::get_details,
            commands::set_user_data,
            commands::set_file_watched,
            commands::list_collections,
            commands::create_collection,
            commands::delete_collection,
            commands::set_collection_item,
            commands::search_tmdb,
            commands::fix_match,
            commands::continue_watching,
            commands::play_file,
            commands::get_file_location,
            commands::test_tmdb,
            commands::remove_library,
            commands::rename_collection,
            commands::reorder_collection,
            commands::fetch_metadata,
            commands::library_health,
            commands::refresh_metadata,
            commands::retry_match,
            commands::set_files_watched,
            commands::cache_stills,
            commands::get_stats,
            commands::clear_cache,
        ])
        .run(tauri::generate_context!());
    if let Err(err) = result {
        eprintln!("error while running mmovie: {err}");
    }
}
