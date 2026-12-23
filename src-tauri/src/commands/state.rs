//! Shared state behind every command: the open vault, its search index, the
//! inbox preview snapshot and the write lock (DESIGN.md#vault-layout).

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::error::{AppError, Result};
use crate::index::Index;
use crate::vault::Vault;

#[derive(Default)]
pub struct AppState {
    pub(super) vault: Mutex<Option<Arc<Vault>>>,
    /// Inbox file content captured at preview time, so the import uses
    /// exactly what was previewed: (file name, text).
    pub(super) inbox_snapshot: Mutex<Option<(String, String)>>,
    /// Search/link index for the open vault (None if it couldn't be opened).
    pub(super) index: Mutex<Option<Index>>,
    /// Serialises every command that changes vault files. They read a note,
    /// change it and write it back, so two at once could lose an update.
    pub(super) writes: Mutex<()>,
    pub closing: AtomicBool,
}

impl AppState {
    pub(super) fn current(&self) -> Result<Arc<Vault>> {
        self.vault.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?.clone().ok_or(AppError::NoVault)
    }

    /// Run a change to vault files: one at a time, and the index is marked
    /// stale *after* the write so a query can't cache the old content.
    pub(super) fn mutate<T>(&self, f: impl FnOnce(&Vault) -> Result<T>) -> Result<T> {
        let vault = self.current()?;
        let result = {
            let _one_at_a_time = self.writes.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?;
            f(&vault)
        };
        self.touch();
        result
    }

    /// The vault changed: the index re-syncs before its next query.
    pub(super) fn touch(&self) {
        if let Ok(mut guard) = self.index.lock() {
            if let Some(index) = guard.as_mut() {
                index.mark_dirty();
            }
        }
    }

    /// Run a query against a freshly synced index.
    pub(super) fn with_index<T>(&self, f: impl FnOnce(&Index) -> Result<T>) -> Result<T> {
        let vault = self.current()?;
        let mut guard = self.index.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?;
        let index = guard.as_mut().ok_or_else(|| AppError::Other("search index unavailable".into()))?;
        index.ensure_fresh(&vault)?;
        f(index)
    }
}

pub(super) fn display_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

pub(super) fn vault_root(state: &AppState) -> Option<PathBuf> {
    state.current().ok().map(|v| v.root().to_path_buf())
}
