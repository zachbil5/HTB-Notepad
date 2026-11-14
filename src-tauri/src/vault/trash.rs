//! Deleting by moving to the vault's `.trash/` folder, so nothing the app
//! deletes is lost for good (the same folder Obsidian uses). Not here: which
//! entries may be deleted; callers such as `boxes::delete` and
//! `entries::delete` decide that.
//!
//! `.trash` is out of reach of everything else: names starting with '.' are
//! reserved (path.rs), so the tree, the search index and every path the
//! frontend can name skip it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::clock::Moment;
use crate::error::{AppError, Result};

use super::path::{is_link, is_md};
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
        self.move_to_trash(&src, rel)
    }

    /// Move a note (.md) or a folder into `.trash/`, like `trash_dir`. Notes
    /// keep their extension: `Test.md` becomes `Test <stamp>.md`.
    pub fn trash(&self, rel: &str) -> Result<String> {
        if rel.is_empty() {
            return Err(AppError::Rejected("the vault folder itself can't be deleted".into()));
        }
        let src = self.resolve(rel)?;
        match fs::symlink_metadata(&src) {
            Ok(m) if m.is_dir() => self.move_to_trash(&src, rel),
            Ok(m) if m.is_file() && is_md(rel) => self.move_to_trash(&src, rel),
            Ok(_) => Err(AppError::Rejected(format!("{rel}: only notes and folders can be deleted"))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err(AppError::NotFound(rel.into())),
            Err(e) => Err(e.into()),
        }
    }

    /// `src` is the already-resolved (checked) path of `rel`.
    fn move_to_trash(&self, src: &Path, rel: &str) -> Result<String> {
        let trash = self.trash_folder()?;
        let name = rel.rsplit('/').next().unwrap_or(rel);
        let (stem, ext) = if src.is_file() {
            name.rsplit_once('.').map(|(s, e)| (s, format!(".{e}"))).unwrap_or((name, String::new()))
        } else {
            (name, String::new())
        };

        let stamp = Moment::now().file_stamp();
        for n in 1..=MAX_SAME_NAME {
            let entry = if n == 1 { format!("{stem} {stamp}{ext}") } else { format!("{stem} {stamp}-{n}{ext}") };
            let dest = trash.join(&entry);
            if fs::symlink_metadata(&dest).is_ok() {
                continue;
            }
            fs::rename(src, &dest)?;
            return Ok(format!("{TRASH_DIR}/{entry}"));
        }
        Err(AppError::Exists(format!("{TRASH_DIR}/{stem} {stamp}{ext}")))
    }

    /// `.trash/`, created if missing; refused if something else has its name.
    fn trash_folder(&self) -> Result<PathBuf> {
        let trash = self.root().join(TRASH_DIR);
        match fs::symlink_metadata(&trash) {
            Ok(m) if is_link(&m) || !m.is_dir() => {
                Err(AppError::Rejected(format!("{TRASH_DIR} in the vault is not a real folder")))
            }
            Ok(_) => Ok(trash),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&trash)?;
                Ok(trash)
            }
            Err(e) => Err(e.into()),
        }
    }
}
