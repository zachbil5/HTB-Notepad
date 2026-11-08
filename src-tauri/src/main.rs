#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod boxes;
mod commands;
mod config;
mod error;
mod export;
mod frontmatter;
mod inbox;
mod index;
mod loot;
mod playbook;
mod references;
mod scan;
mod services;
mod template;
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
        .plugin(tauri_plugin_opener::init())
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
            commands::preview_scan,
            commands::import_scan,
            commands::get_guide,
            commands::set_step_state,
            commands::set_step_command,
            commands::seed_playbooks,
            commands::open_reference,
            commands::pick_inbox,
            commands::list_inbox,
            commands::preview_inbox,
            commands::import_inbox,
            commands::search,
            commands::backlinks,
            commands::resolve_link,
            commands::get_loot,
            commands::save_loot,
            commands::get_progress,
            commands::export_preview,
            commands::export_save,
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
