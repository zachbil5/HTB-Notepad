//! Loot types and the cleaning every value goes through before it is saved.

use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};
use crate::text;

pub(super) const MAX_ROWS: usize = 1000;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Credential {
    pub service: String,
    pub username: String,
    pub secret: String,
    pub source: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HashEntry {
    pub user: String,
    pub hash: String,
    pub kind: String,
    pub cracked: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Loot {
    pub credentials: Vec<Credential>,
    pub users: Vec<String>,
    pub hashes: Vec<HashEntry>,
    pub user_flag: String,
    pub root_flag: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LootView {
    pub loot: Loot,
    pub path: String,
    /// Milestones that were ticked automatically because a flag was added.
    pub owned: Vec<String>,
}

/// Loot as counts, for stats (never the values themselves).
#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LootTally {
    pub credentials: usize,
    pub users: usize,
    pub hashes: usize,
    pub cracked: usize,
    pub user_flag: bool,
    pub root_flag: bool,
}

/// One table cell / list item: no control or invisible characters, single
/// line, length-capped.
fn clean(s: &str, max: usize) -> String {
    text::one_line(s, max)
}

pub(super) fn flag(s: &str) -> Result<String> {
    let f = clean(s, 128);
    let ok = f.chars().all(|c| c.is_ascii_alphanumeric() || "{}_-!.@$#".contains(c));
    if ok {
        Ok(f)
    } else {
        Err(AppError::Rejected("flag contains unexpected characters".into()))
    }
}

pub(super) fn validated(loot: &Loot) -> Result<Loot> {
    if loot.credentials.len() > MAX_ROWS || loot.users.len() > MAX_ROWS || loot.hashes.len() > MAX_ROWS {
        return Err(AppError::Rejected(format!("at most {MAX_ROWS} entries per section")));
    }
    let mut users: Vec<String> = Vec::new();
    for u in &loot.users {
        let u = clean(u, 200);
        if !u.is_empty() && !users.contains(&u) {
            users.push(u);
        }
    }
    Ok(Loot {
        credentials: loot
            .credentials
            .iter()
            .map(|c| Credential {
                service: clean(&c.service, 100),
                username: clean(&c.username, 200),
                secret: clean(&c.secret, 2000),
                source: clean(&c.source, 200),
            })
            .filter(|c| !(c.service.is_empty() && c.username.is_empty() && c.secret.is_empty()))
            .collect(),
        users,
        hashes: loot
            .hashes
            .iter()
            .map(|h| HashEntry {
                user: clean(&h.user, 200),
                hash: clean(&h.hash, 4000),
                kind: clean(&h.kind, 60),
                cracked: clean(&h.cracked, 2000),
            })
            .filter(|h| !h.hash.is_empty())
            .collect(),
        user_flag: flag(&loot.user_flag)?,
        root_flag: flag(&loot.root_flag)?,
    })
}
