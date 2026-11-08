#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod boxes;
mod commands;
mod config;
mod error;
mod frontmatter;
mod validate;
mod vault;

use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{Manager, WindowEvent};

use commands::AppState;

/// If the frontend doesn't confirm within this window, close anyway.
const CLOSE_GRACE: Duration = Duration::from_millis(2500);

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::pick_vault,
            commands::open_last_vault,
            commands::list_tree,
            commands::read_note,
            commands::write_note,
            commands::create_note,
            commands::create_folder,
            commands::create_box,
            commands::get_box,
            commands::update_box,
            commands::append_timeline,
            commands::close_window,
        ])
        .on_window_event(|window, event| {
            // Give the editor a chance to flush its autosave before closing.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.state::<AppState>().closing.swap(true, Ordering::SeqCst) {
                    return; // second request: let it close
                }
                api.prevent_close();
                if let Some(wv) = window.app_handle().get_webview_window(window.label()) {
                    let _ = wv.eval("window.__htbFlushAndClose ? window.__htbFlushAndClose() : null");
                }
                let w = window.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(CLOSE_GRACE);
                    let _ = w.destroy();
                });
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running HTB Notepad");
}
