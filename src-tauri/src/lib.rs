//! HTB Notepad's Rust side: the vault, box workspaces, playbooks, scan import,
//! search, loot and export, and the IPC commands the webview calls
//! (DESIGN.md#architecture). `main.rs` only calls `run()`.

mod boxes;
mod clock;
mod commands;
mod config;
mod drills;
mod entries;
mod error;
mod evidence;
mod export;
mod findings;
mod frontmatter;
mod getting_started;
mod inbox;
mod lines;
mod index;
mod loot;
mod markdown;
mod playbook;
mod references;
mod scan;
mod services;
mod starter;
mod summary;
mod startup;
mod template;
mod text;
mod usage;
mod validate;
mod vault;

/// Entry points for the fuzz targets in `fuzz/` (built with `--cfg fuzzing`
/// by cargo-fuzz only). Each one feeds untrusted text to a parser and checks
/// the invariant that parser promises.
#[cfg(fuzzing)]
#[doc(hidden)]
pub mod fuzz_api {
    use crate::markdown::{fenced, CodeBlocks};

    /// nmap output (XML, normal, grepable): an error at worst, never a crash.
    pub fn scan(text: &str) {
        let _ = crate::scan::parse(text);
    }

    /// Frontmatter that parses survives a write and re-read unchanged.
    pub fn frontmatter(doc: &str) {
        if let Ok((Some(fm), _)) = crate::frontmatter::split(doc) {
            let again = crate::frontmatter::serialize(&fm);
            let (back, _) = crate::frontmatter::split(&format!("{again}body\n")).expect("serialized frontmatter parses");
            assert_eq!(back, Some(fm));
        }
    }

    /// A hand-edited loot.md never crashes parsing or re-rendering.
    pub fn loot(doc: &str) {
        let loot = crate::loot::parse_doc(doc);
        let _ = crate::loot::render_doc(doc, &loot);
    }

    /// Pasted output inside `fenced` can never end the code block early.
    pub fn fences(text: &str) {
        let out = fenced("", text);
        let mut blocks = CodeBlocks::default();
        for line in out.lines() {
            assert!(blocks.in_code(line), "escaped the fence: {out:?}");
        }
        assert!(!blocks.in_code("after"), "fence left open: {out:?}");
    }

    /// Tool output stored as evidence never leaves its code block, the link
    /// added to a note is never inside code, and every suggested host is a
    /// valid hostname in canonical form.
    pub fn evidence(text: &str) {
        let doc = crate::evidence::note_doc("dig", "t", "s", text);
        let mut blocks = CodeBlocks::default();
        for line in doc.lines().skip(4) {
            assert!(blocks.in_code(line), "escaped the note: {doc:?}");
        }
        assert!(!blocks.in_code("after"), "note left open: {doc:?}");
        let link = "- t · dig: [[boxes/B/scans/x-dig]]";
        let out = crate::evidence::link_into(text, link);
        let mut blocks = CodeBlocks::default();
        assert!(out.lines().any(|l| !blocks.in_code(l) && l == link), "link inside code: {out:?}");
        let s = crate::evidence::suggest(text, None, &[]);
        for h in s.hosts.iter().chain(s.domain.iter()) {
            assert_eq!(crate::validate::hostname(h).ok().as_deref(), Some(h.as_str()), "bad host {h:?}");
        }
    }

    /// A hand-written playbook is an error at worst, never a crash.
    pub fn playbook(doc: &str) {
        let _ = crate::playbook::parse("playbooks/fuzz.md", doc);
        let _ = crate::index::extract_links(doc);
    }

    /// `secret\0text`: a loot value (4+ lower-case characters) never
    /// survives export redaction.
    pub fn redact(input: &str) {
        let Some((secret, text)) = input.split_once('\0') else { return };
        let (out, _) = crate::export::redact(text, &[secret.to_string()]);
        let checkable = secret.chars().count() >= 4
            && secret.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "!@#$%^&*_+=-".contains(c));
        if checkable {
            assert!(!out.contains(secret), "leaked {secret:?} in {out:?}");
        }
    }
}

use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{Manager, WindowEvent};

use commands::AppState;

/// If the frontend doesn't confirm within this window, close anyway.
const CLOSE_GRACE: Duration = Duration::from_millis(2500);

/// Build and run the app (called from main.rs).
pub fn run() {
    startup::begin();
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
            commands::vault::delete_entry,
            commands::boxes::create_box,
            commands::boxes::get_box,
            commands::boxes::update_box,
            commands::boxes::delete_box,
            commands::boxes::append_timeline,
            commands::scan::preview_scan,
            commands::scan::import_scan,
            commands::scan::add_service,
            commands::guide::get_guide,
            commands::guide::set_step_state,
            commands::guide::set_step_command,
            commands::guide::reveal_hint,
            commands::guide::add_starter_hints,
            commands::guide::retro_lessons,
            commands::guide::promote_lesson,
            commands::drills::drill_overview,
            commands::drills::drill_session,
            commands::drills::grade_card,
            commands::findings::box_findings,
            commands::findings::set_finding,
            commands::findings::save_finding,
            commands::findings::delete_finding,
            commands::guide::seed_playbooks,
            commands::guide::refresh_welcome,
            commands::guide::getting_started,
            commands::guide::open_reference,
            commands::scan::pick_inbox,
            commands::scan::list_inbox,
            commands::scan::preview_inbox,
            commands::scan::import_inbox,
            commands::evidence::preview_evidence,
            commands::evidence::add_evidence,
            commands::evidence::preview_inbox_evidence,
            commands::evidence::add_inbox_evidence,
            commands::search::search,
            commands::search::backlinks,
            commands::search::resolve_link,
            commands::loot::get_loot,
            commands::loot::save_loot,
            commands::summary::vault_summary,
            commands::summary::box_usage,
            commands::export::export_preview,
            commands::export::export_save,
            commands::vault::close_window,
        ])
        .setup(|_| {
            startup::mark("tauri setup");
            Ok(())
        })
        .on_page_load(|webview, payload| {
            if webview.label() == "main" {
                startup::mark(&format!("page load {:?}", payload.event()));
            }
        })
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

#[cfg(test)]
mod ipc_surface_tests;
