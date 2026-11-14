//! Deleting by moving to the vault's `.trash/` folder, so nothing the app
//! deletes is lost for good (the same folder Obsidian uses). Not here: which
//! folders may be deleted; callers such as `boxes::delete` decide that.
//!
//! `.trash` is out of reach of everything else: names starting with '.' are
//! reserved (path.rs), so the tree, the search index and every path the
//! frontend can name skip it.

use std::fs;
use std::io;

use crate::clock::Moment;
use crate::error::{AppError, Result};

use super::path::is_link;
use super::store::Vault;

pub const TRASH_DIR: &str = ".trash";

/// How many same-second deletes of one name get their own trash entry.
const MAX_SAME_NAME: usize = 50;

impl Vault {
    /// Move a vault folder into `.trash/` as `<name> <stamp>`, so earlier
    /// deletes of the same name are kept. Returns its vault-relative path.
    pub fn trash_dir(&self, rel: &str) -> Result<String> {
        if rel.is_empty() {
            return Err(AppError::Rejected("the vault folder itself can't be deleted".into()));
        }
        // Validates every component and refuses links along the way.
        let src = self.resolve_dir(rel)?;
        let name = rel.rsplit('/').next().unwrap_or(rel);

        let trash = self.root().join(TRASH_DIR);
        match fs::symlink_metadata(&trash) {
            Ok(m) if is_link(&m) || !m.is_dir() => {
                return Err(AppError::Rejected(format!("{TRASH_DIR} in the vault is not a real folder")));
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => fs::create_dir(&trash)?,
            Err(e) => return Err(e.into()),
        }

        let stamp = Moment::now().file_stamp();
        for n in 1..=MAX_SAME_NAME {
            let entry = if n == 1 { format!("{name} {stamp}") } else { format!("{name} {stamp}-{n}") };
            let dest = trash.join(&entry);
            if fs::symlink_metadata(&dest).is_ok() {
                continue;
            }
            fs::rename(&src, &dest)?;
            return Ok(format!("{TRASH_DIR}/{entry}"));
        }
        Err(AppError::Exists(format!("{TRASH_DIR}/{name} {stamp}")))
    }
}
