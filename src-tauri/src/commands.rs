//! IPC surface. Keep it small: every command here is also allowlisted in
//! build.rs, capabilities/main.json and isolation/index.js.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::boxes::{self, BoxPatch, BoxView, LogKind, NewBox};
use crate::config;
use crate::error::{AppError, Result};
use crate::inbox::{Inbox, InboxFile};
use crate::boxes::BoxMeta;
use crate::export::{self, ExportOptions, ExportPreview};
use crate::index::{Backlink, Index, SearchHit, TechniqueUsage};
use crate::loot::{self, Loot, LootView};
use crate::playbook::{self, Guide, StepState};
use crate::references;
use crate::scan::{self, ScanPreview};
use crate::services::{self, ImportResult};
use crate::vault::{Entry, Vault};

#[derive(Default)]
pub struct AppState {
    vault: Mutex<Option<Arc<Vault>>>,
    /// Inbox file content captured at preview time, so the import uses
    /// exactly what was previewed: (file name, text).
    inbox_snapshot: Mutex<Option<(String, String)>>,
    /// Search/link index for the open vault (None if it couldn't be opened).
    index: Mutex<Option<Index>>,
    /// Serialises every command that changes vault files. They read a note,
    /// change it and write it back, so two at once could lose an update.
    writes: Mutex<()>,
    pub closing: AtomicBool,
}

impl AppState {
    fn current(&self) -> Result<Arc<Vault>> {
        self.vault.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?.clone().ok_or(AppError::NoVault)
    }

    /// Run a change to vault files: one at a time, and the index is marked
    /// stale *after* the write so a query can't cache the old content.
    fn mutate<T>(&self, f: impl FnOnce(&Vault) -> Result<T>) -> Result<T> {
        let vault = self.current()?;
        let result = {
            let _one_at_a_time = self.writes.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?;
            f(&vault)
        };
        self.touch();
        result
    }

    /// The vault changed: the index re-syncs before its next query.
    fn touch(&self) {
        if let Ok(mut guard) = self.index.lock() {
            if let Some(index) = guard.as_mut() {
                index.mark_dirty();
            }
        }
    }

    /// Run a query against a freshly synced index.
    fn with_index<T>(&self, f: impl FnOnce(&Index) -> Result<T>) -> Result<T> {
        let vault = self.current()?;
        let mut guard = self.index.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?;
        let index = guard.as_mut().ok_or_else(|| AppError::Other("search index unavailable".into()))?;
        index.ensure_fresh(&vault)?;
        f(index)
    }
}

#[derive(Serialize)]
pub struct VaultInfo {
    name: String,
    scaffolded: bool,
}

fn activate(app: &AppHandle, state: &AppState, path: &Path) -> Result<VaultInfo> {
    let vault = Vault::open(path)?;
    let scaffolded = vault.scaffold_if_empty()?;
    let info = VaultInfo { name: vault.name(), scaffolded };

    let mut cfg = config::load(app);
    cfg.last_vault = Some(vault.root().to_path_buf());
    let _ = config::save(app, &cfg); // not fatal: worst case we ask again next launch

    let index = Index::open(&vault).and_then(|mut i| i.sync(&vault).map(|_| i));
    if let Err(e) = &index {
        eprintln!("search index unavailable: {e}");
    }
    *state.index.lock().map_err(|_| AppError::Other("state lock poisoned".into()))? = index.ok();
    *state.vault.lock().map_err(|_| AppError::Other("state lock poisoned".into()))? = Some(Arc::new(vault));
    Ok(info)
}

/// The folder picker runs in Rust, so the webview never needs dialog permissions.
#[tauri::command]
pub async fn pick_vault(app: AppHandle, state: State<'_, AppState>) -> Result<Option<VaultInfo>> {
    let handle = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        handle.dialog().file().set_title("Open or create a vault folder").blocking_pick_folder()
    })
    .await
    .map_err(|e| AppError::Other(e.to_string()))?;

    let Some(folder) = picked else { return Ok(None) };
    let path = folder.into_path().map_err(|e| AppError::Other(e.to_string()))?;
    activate(&app, &state, &path).map(Some)
}

#[tauri::command]
pub async fn open_last_vault(app: AppHandle, state: State<'_, AppState>) -> Result<Option<VaultInfo>> {
    match config::load(&app).last_vault {
        Some(p) if p.is_dir() => activate(&app, &state, &p).map(Some),
        _ => Ok(None),
    }
}

#[tauri::command]
pub async fn list_tree(state: State<'_, AppState>) -> Result<Vec<Entry>> {
    state.current()?.tree()
}

#[tauri::command]
pub async fn read_note(state: State<'_, AppState>, path: String) -> Result<String> {
    state.current()?.read_note(&path)
}

#[tauri::command]
pub async fn write_note(state: State<'_, AppState>, path: String, content: String) -> Result<()> {
    state.mutate(|v| v.write_note(&path, &content))
}

#[tauri::command]
pub async fn create_note(state: State<'_, AppState>, parent: String, name: String) -> Result<String> {
    state.mutate(|v| v.create_note(&parent, &name))
}

#[tauri::command]
pub async fn create_folder(state: State<'_, AppState>, parent: String, name: String) -> Result<String> {
    state.mutate(|v| v.create_folder(&parent, &name))
}

#[tauri::command]
pub async fn create_box(state: State<'_, AppState>, input: NewBox) -> Result<BoxView> {
    state.mutate(|v| boxes::create(v, input))
}

#[tauri::command]
pub async fn get_box(state: State<'_, AppState>, name: String) -> Result<BoxView> {
    let vault = state.current()?;
    boxes::get(&vault, &name)
}

#[tauri::command]
pub async fn update_box(state: State<'_, AppState>, name: String, patch: BoxPatch) -> Result<BoxView> {
    state.mutate(|v| boxes::update(v, &name, patch))
}

#[tauri::command]
pub async fn append_timeline(state: State<'_, AppState>, name: String, kind: LogKind, text: String) -> Result<()> {
    state.mutate(|v| boxes::log(v, &name, kind, &text))
}

/// Called by the frontend once pending edits are flushed.
#[tauri::command]
pub async fn close_window(window: tauri::Window) -> Result<()> {
    window.destroy().map_err(|e| AppError::Other(e.to_string()))
}

// ---- M2: scans, playbooks, references, inbox ----

#[tauri::command]
pub async fn preview_scan(text: String) -> Result<ScanPreview> {
    scan::parse(&text)
}

#[tauri::command]
pub async fn import_scan(state: State<'_, AppState>, name: String, text: String) -> Result<ImportResult> {
    state.mutate(|v| services::import(v, &name, &text, "pasted output"))
}

#[tauri::command]
pub async fn get_guide(state: State<'_, AppState>, name: String, path: String) -> Result<Guide> {
    let vault = state.current()?;
    playbook::guide(&vault, &name, &path)
}

#[tauri::command]
pub async fn set_step_state(state: State<'_, AppState>, path: String, key: String, step_state: StepState) -> Result<()> {
    state.mutate(|v| playbook::set_step_state(v, &path, &key, step_state))
}

#[tauri::command]
pub async fn set_step_command(state: State<'_, AppState>, playbook: String, step: String, cmd: String) -> Result<()> {
    state.mutate(|v| playbook::set_step_command(v, &playbook, &step, &cmd))
}

#[tauri::command]
pub async fn seed_playbooks(state: State<'_, AppState>) -> Result<usize> {
    state.mutate(playbook::seed)
}

/// Open a built-in reference in the system browser. Only URLs from the
/// built-in list can be opened; writeups only for retired boxes.
#[tauri::command]
pub async fn open_reference(app: AppHandle, state: State<'_, AppState>, id: String, name: Option<String>) -> Result<()> {
    let r = references::find(&id).ok_or_else(|| AppError::NotFound(format!("reference {id}")))?;
    if r.retired_only {
        let vault = state.current()?;
        let retired = match name {
            Some(n) => boxes::get(&vault, &n)?.meta.retired,
            None => false,
        };
        if !retired {
            return Err(AppError::Rejected("writeups are only offered for boxes marked retired (HTB rules)".into()));
        }
    }
    app.opener().open_url(r.url, None::<&str>).map_err(|e| AppError::Other(e.to_string()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxStatus {
    path: Option<String>,
    files: Vec<InboxFile>,
    error: Option<String>,
}

fn display_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

fn vault_root(state: &AppState) -> Option<PathBuf> {
    state.current().ok().map(|v| v.root().to_path_buf())
}

fn open_inbox(app: &AppHandle, state: &AppState) -> Result<Inbox> {
    let path = config::load(app).inbox.ok_or_else(|| AppError::Rejected("no inbox folder is set".into()))?;
    Inbox::open(&path, vault_root(state).as_deref())
}

fn inbox_status(app: &AppHandle, state: &AppState) -> InboxStatus {
    let Some(path) = config::load(app).inbox else {
        return InboxStatus { path: None, files: Vec::new(), error: None };
    };
    match Inbox::open(&path, vault_root(state).as_deref()).and_then(|i| i.list()) {
        Ok(files) => InboxStatus { path: Some(display_path(&path)), files, error: None },
        Err(e) => InboxStatus { path: Some(display_path(&path)), files: Vec::new(), error: Some(e.to_string()) },
    }
}

#[tauri::command]
pub async fn pick_inbox(app: AppHandle, state: State<'_, AppState>) -> Result<Option<InboxStatus>> {
    let handle = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        handle.dialog().file().set_title("Choose the shared-folder inbox (not your vault)").blocking_pick_folder()
    })
    .await
    .map_err(|e| AppError::Other(e.to_string()))?;
    let Some(folder) = picked else { return Ok(None) };
    let path = folder.into_path().map_err(|e| AppError::Other(e.to_string()))?;
    let inbox = Inbox::open(&path, vault_root(&state).as_deref())?;
    let mut cfg = config::load(&app);
    cfg.inbox = Some(inbox.root().to_path_buf());
    config::save(&app, &cfg)?;
    Ok(Some(inbox_status(&app, &state)))
}

#[tauri::command]
pub async fn list_inbox(app: AppHandle, state: State<'_, AppState>) -> Result<InboxStatus> {
    Ok(inbox_status(&app, &state))
}

#[tauri::command]
pub async fn preview_inbox(app: AppHandle, state: State<'_, AppState>, file: String) -> Result<ScanPreview> {
    let text = open_inbox(&app, &state)?.read(&file)?;
    let preview = scan::parse(&text)?;
    *state.inbox_snapshot.lock().map_err(|_| AppError::Other("state lock poisoned".into()))? = Some((file, text));
    Ok(preview)
}

#[tauri::command]
pub async fn import_inbox(app: AppHandle, state: State<'_, AppState>, name: String, file: String) -> Result<ImportResult> {
    let inbox = open_inbox(&app, &state)?;
    let snapshot = state.inbox_snapshot.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?.take();
    let text = match snapshot {
        Some((f, text)) if f == file => text,
        _ => return Err(AppError::Rejected("preview the file before importing it".into())),
    };
    let result = state.mutate(|v| services::import(v, &name, &text, &format!("inbox file {file}")))?;
    inbox.remove(&file)?;
    Ok(result)
}

// ---- M3: search, links, loot ----

#[tauri::command]
pub async fn search(state: State<'_, AppState>, query: String) -> Result<Vec<SearchHit>> {
    if query.len() > 500 {
        return Err(AppError::Rejected("search text is too long".into()));
    }
    state.with_index(|i| i.search(&query, 30))
}

#[tauri::command]
pub async fn backlinks(state: State<'_, AppState>, path: String) -> Result<Vec<Backlink>> {
    state.with_index(|i| i.backlinks(&path))
}

#[tauri::command]
pub async fn resolve_link(state: State<'_, AppState>, target: String) -> Result<Option<String>> {
    if target.len() > 300 {
        return Ok(None);
    }
    state.with_index(|i| i.resolve(&target))
}

#[tauri::command]
pub async fn get_loot(state: State<'_, AppState>, name: String) -> Result<LootView> {
    let vault = state.current()?;
    loot::get(&vault, &name)
}

#[tauri::command]
pub async fn save_loot(state: State<'_, AppState>, name: String, loot: Loot) -> Result<LootView> {
    state.mutate(|v| loot::save(v, &name, &loot))
}

// ---- M4: progress, writeup export ----

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    boxes: Vec<BoxMeta>,
    /// Boxes whose box.md couldn't be read: (name, error).
    broken: Vec<(String, String)>,
    techniques: Vec<TechniqueUsage>,
}

#[tauri::command]
pub async fn get_progress(state: State<'_, AppState>) -> Result<Progress> {
    let vault = state.current()?;
    let (mut boxes, mut broken) = (Vec::new(), Vec::new());
    for name in boxes::list_names(&vault) {
        match boxes::get(&vault, &name) {
            Ok(b) => boxes.push(b.meta),
            Err(e) => broken.push((name, e.to_string())),
        }
    }
    let techniques = state.with_index(|i| i.technique_usage())?;
    Ok(Progress { boxes, broken, techniques })
}

#[tauri::command]
pub async fn export_preview(state: State<'_, AppState>, name: String, options: ExportOptions) -> Result<ExportPreview> {
    let vault = state.current()?;
    export::build(&vault, &name, options)
}

/// Build the redacted writeup and save it where the user picks (native
/// Save dialog in Rust; the webview has no file-write access).
#[tauri::command]
pub async fn export_save(app: AppHandle, state: State<'_, AppState>, name: String, options: ExportOptions) -> Result<Option<String>> {
    let vault = state.current()?;
    let preview = export::build(&vault, &name, options)?;
    let handle = app.clone();
    let file_name = preview.file_name.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        handle
            .dialog()
            .file()
            .set_title("Save writeup")
            .set_file_name(&file_name)
            .add_filter("Markdown", &["md"])
            .blocking_save_file()
    })
    .await
    .map_err(|e| AppError::Other(e.to_string()))?;
    let Some(target) = picked else { return Ok(None) };
    let mut path = target.into_path().map_err(|e| AppError::Other(e.to_string()))?;
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) {
        path.set_extension("md");
    }
    crate::vault::atomic_write(&path, preview.text.as_bytes())?;
    Ok(Some(display_path(&path)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn concurrent_changes_are_not_lost() {
        let dir = tempfile::tempdir().unwrap();
        let vault = Vault::open(dir.path()).unwrap();
        let input = NewBox {
            name: "Lame".into(),
            ip: "10.10.10.3".into(),
            domain: String::new(),
            hosts: vec![],
            os: boxes::Os::Linux,
            difficulty: boxes::Difficulty::Easy,
            profile: boxes::Profile::Parrot,
            vars: BTreeMap::new(),
        };
        boxes::create(&vault, input).unwrap();
        let state = Arc::new(AppState::default());
        *state.vault.lock().unwrap() = Some(Arc::new(vault));

        let threads: Vec<_> = (0..8)
            .map(|t| {
                let state = Arc::clone(&state);
                std::thread::spawn(move || {
                    for i in 0..25 {
                        state.mutate(|v| boxes::log(v, "Lame", LogKind::Note, &format!("entry {t}-{i}"))).unwrap();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        let timeline = state.current().unwrap().read_note("boxes/Lame/timeline.md").unwrap();
        assert_eq!(timeline.matches("entry ").count(), 200, "every entry survives");
    }
}
