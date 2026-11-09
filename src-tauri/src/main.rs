#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod boxes;
mod clock;
mod commands;
mod config;
mod error;
mod export;
mod frontmatter;
mod inbox;
mod index;
mod loot;
mod markdown;
mod playbook;
mod references;
mod scan;
mod services;
mod starter;
mod template;
mod text;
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
            commands::vault::pick_vault,
            commands::vault::open_last_vault,
            commands::vault::list_tree,
            commands::vault::read_note,
            commands::vault::write_note,
            commands::vault::create_note,
            commands::vault::create_folder,
            commands::boxes::create_box,
            commands::boxes::get_box,
            commands::boxes::update_box,
            commands::boxes::append_timeline,
            commands::scan::preview_scan,
            commands::scan::import_scan,
            commands::guide::get_guide,
            commands::guide::set_step_state,
            commands::guide::set_step_command,
            commands::guide::seed_playbooks,
            commands::guide::open_reference,
            commands::scan::pick_inbox,
            commands::scan::list_inbox,
            commands::scan::preview_inbox,
            commands::scan::import_inbox,
            commands::search::search,
            commands::search::backlinks,
            commands::search::resolve_link,
            commands::loot::get_loot,
            commands::loot::save_loot,
            commands::progress::get_progress,
            commands::export::export_preview,
            commands::export::export_save,
            commands::vault::close_window,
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

/// The IPC surface is declared in five places (DESIGN §6.9). A command that is
/// missing from any of them fails only at runtime, so check they all agree.
#[cfg(test)]
mod command_list_tests {
    use std::collections::BTreeSet;

    fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
        let from = text.find(start).unwrap_or_else(|| panic!("{start:?} not found")) + start.len();
        let to = text[from..].find(end).unwrap_or_else(|| panic!("{end:?} not found")) + from;
        &text[from..to]
    }

    /// Every '…' or "…" string in `text`.
    fn quoted(text: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut chars = text.char_indices();
        while let Some((i, c)) = chars.next() {
            if c == '\'' || c == '"' {
                if let Some(len) = text[i + 1..].find(c) {
                    out.insert(text[i + 1..i + 1 + len].to_string());
                    chars.nth(len);
                }
            }
        }
        out
    }

    #[test]
    fn command_lists_agree() {
        let handler: BTreeSet<String> = between(include_str!("main.rs"), "generate_handler![", "]")
            .split(',')
            .filter_map(|c| c.trim().strip_prefix("commands::"))
            .filter_map(|path| path.rsplit("::").next().map(str::to_string))
            .collect();
        let build = quoted(between(include_str!("../build.rs"), ".commands(&[", "]"));
        let caps: BTreeSet<String> = quoted(between(include_str!("../capabilities/main.json"), "\"permissions\"", "]"))
            .into_iter()
            .filter(|p| p != ": [")
            .filter_map(|p| p.strip_prefix("allow-").map(|c| c.replace('-', "_")))
            .collect();
        let isolation = quoted(between(include_str!("../../isolation/index.js"), "new Set([", "])"));
        let api_src = include_str!("../../src/lib/api/commands.ts");
        let api: BTreeSet<String> = api_src
            .match_indices("invoke")
            .filter_map(|(i, _)| {
                let rest = &api_src[i + "invoke".len()..];
                let rest = if rest.starts_with('<') { &rest[rest.find(">('")? + 1..] } else { rest };
                let name = rest.strip_prefix("('")?;
                Some(name[..name.find('\'')?].to_string())
            })
            .collect();

        assert!(handler.len() > 20, "parsed {} handler commands", handler.len());
        assert_eq!(build, handler, "build.rs AppManifest vs main.rs generate_handler!");
        assert_eq!(caps, handler, "capabilities/main.json vs main.rs");
        assert_eq!(isolation, handler, "isolation/index.js ALLOWED vs main.rs");
        assert_eq!(api, handler, "src/lib/api/commands.ts invoke calls vs main.rs");
    }
}
