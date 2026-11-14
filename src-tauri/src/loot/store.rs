//! Reading and saving a box's loot; saving a flag ticks that milestone.

use crate::boxes::{self, BoxPatch};
use crate::error::{AppError, Result};
use crate::validate;
use crate::vault::Vault;

use super::doc::{parse, render};
use super::model::{validated, Loot, LootTally, LootView};

fn loot_path(name: &str) -> Result<String> {
    Ok(format!("boxes/{}/loot.md", validate::box_name(name)?))
}

pub fn get(vault: &Vault, name: &str) -> Result<LootView> {
    let path = loot_path(name)?;
    let doc = match vault.read_note(&path) {
        Ok(d) => d,
        Err(AppError::NotFound(_)) => String::new(),
        Err(e) => return Err(e),
    };
    Ok(LootView { loot: parse(&doc), path, owned: Vec::new() })
}

/// How much loot a box has, as counts only: no value leaves this function.
pub fn tally(vault: &Vault, name: &str) -> Result<LootTally> {
    let l = get(vault, name)?.loot;
    Ok(LootTally {
        credentials: l.credentials.len(),
        users: l.users.len(),
        hashes: l.hashes.len(),
        cracked: l.hashes.iter().filter(|h| !h.cracked.trim().is_empty()).count(),
        user_flag: !l.user_flag.trim().is_empty(),
        root_flag: !l.root_flag.trim().is_empty(),
    })
}

/// Save loot. Adding a user or root flag also ticks that milestone on the
/// box (the flag value itself is never written to the timeline).
pub fn save(vault: &Vault, name: &str, loot: &Loot) -> Result<LootView> {
    let path = loot_path(name)?;
    let bx = boxes::get(vault, name)?;
    let loot = validated(loot)?;
    let doc = match vault.read_note(&path) {
        Ok(d) => d,
        Err(AppError::NotFound(_)) => format!("# {} · Loot\n", bx.meta.name),
        Err(e) => return Err(e),
    };
    let out = render(&doc, &loot);
    if vault.read_note(&path).is_ok() {
        vault.write_note(&path, &out)?;
    } else {
        vault.create_file(&path, &out)?;
    }

    let mut owned = Vec::new();
    let patch = BoxPatch {
        user_owned: (!loot.user_flag.is_empty() && bx.meta.user_owned.is_none()).then_some(true),
        root_owned: (!loot.root_flag.is_empty() && bx.meta.root_owned.is_none()).then_some(true),
        ..Default::default()
    };
    if patch.user_owned.is_some() {
        owned.push("user".to_string());
    }
    if patch.root_owned.is_some() {
        owned.push("root".to_string());
    }
    if !owned.is_empty() {
        boxes::update(vault, &bx.meta.name, patch)?;
    }
    Ok(LootView { loot: parse(&out), path, owned })
}
