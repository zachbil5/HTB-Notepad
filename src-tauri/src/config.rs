//! Small app-level settings stored in the OS config dir (not in the vault).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, Result};
use crate::vault::atomic_write;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    pub last_vault: Option<PathBuf>,
    /// Shared-folder inbox from the attack VM (docs/security.md#shared-folder-inbox).
    #[serde(default)]
    pub inbox: Option<PathBuf>,
}

fn path(app: &AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_config_dir().map_err(|e| AppError::Other(e.to_string()))?;
    Ok(dir.join("config.json"))
}

pub fn load(app: &AppHandle) -> Config {
    path(app)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(app: &AppHandle, cfg: &Config) -> Result<()> {
    let p = path(app)?;
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_vec_pretty(cfg).map_err(|e| AppError::Other(e.to_string()))?;
    atomic_write(&p, &json)?;
    Ok(())
}
