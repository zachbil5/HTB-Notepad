//! The index database: opening it, its schema, and keeping it in step with
//! the notes on disk (only changed notes are re-read).

use std::collections::HashMap;
use std::fs;
use std::io;
use std::time::{Duration, Instant};

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{AppError, Result};
use crate::markdown::{heading, CodeBlocks};
use crate::vault::{is_link, Vault};

use super::links::extract_links;

const SCHEMA_VERSION: &str = "2"; // 2: loot.md indexed by title only
const RESYNC_AFTER: Duration = Duration::from_secs(2);

pub struct Index {
    pub(super) conn: Connection,
    pub(super) last_sync: Option<Instant>,
    pub(super) dirty: bool,
}

pub(super) fn db_err(e: rusqlite::Error) -> AppError {
    AppError::Other(format!("search index: {e}"))
}

fn box_of(path: &str) -> Option<String> {
    let mut parts = path.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(crate::boxes::BOXES_DIR), Some(name), Some(_)) => Some(name.to_string()),
        _ => None,
    }
}

/// Loot notes hold secrets: they're indexed by title only, so search
/// snippets and backlink context never show passwords or flags.
fn is_loot(path: &str) -> bool {
    box_of(path).is_some() && path.rsplit('/').next().is_some_and(|f| f.eq_ignore_ascii_case("loot.md"))
}

pub(super) fn stem(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.strip_suffix(".md").or_else(|| file.strip_suffix(".MD")).unwrap_or(file)
}

fn title_of(path: &str, text: &str) -> String {
    let body = match crate::frontmatter::split(text) {
        Ok((_, body)) => body,
        Err(_) => text,
    };
    let mut code = CodeBlocks::default();
    body.lines()
        .find_map(|l| {
            let in_code = code.in_code(l); // every line, so fences are tracked
            heading(l).filter(|(level, _)| *level == 1 && !in_code).map(|(_, t)| t)
        })
        .map(|t| t.trim().chars().take(200).collect())
        .unwrap_or_else(|| stem(path).to_string())
}

impl Index {
    pub fn open(vault: &Vault) -> Result<Self> {
        let dir = vault.root().join(".index");
        match fs::symlink_metadata(&dir) {
            Ok(m) if is_link(&m) || !m.is_dir() => {
                return Err(AppError::Rejected(".index must be a real folder".into()));
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => fs::create_dir(&dir)?,
            Err(e) => return Err(e.into()),
        }
        let db = dir.join("index.db");
        if let Ok(m) = fs::symlink_metadata(&db) {
            if is_link(&m) || !m.is_file() {
                return Err(AppError::Rejected(".index/index.db must be a real file".into()));
            }
        }
        let conn = Connection::open(&db).map_err(db_err)?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT);")
            .map_err(db_err)?;
        let version: Option<String> =
            conn.query_row("SELECT value FROM meta WHERE key='schema'", [], |r| r.get(0)).optional().map_err(db_err)?;
        if version.as_deref() != Some(SCHEMA_VERSION) {
            conn.execute_batch(
                "DROP TABLE IF EXISTS notes; DROP TABLE IF EXISTS fts; DROP TABLE IF EXISTS links;
                 CREATE TABLE notes(id INTEGER PRIMARY KEY, path TEXT UNIQUE NOT NULL, stem TEXT NOT NULL,
                                    title TEXT NOT NULL, box TEXT, mtime INTEGER NOT NULL, size INTEGER NOT NULL);
                 CREATE INDEX notes_stem ON notes(stem);
                 CREATE VIRTUAL TABLE fts USING fts5(title, body, tokenize='unicode61 remove_diacritics 2');
                 CREATE TABLE links(src_id INTEGER NOT NULL, target TEXT NOT NULL, line TEXT NOT NULL);
                 CREATE INDEX links_target ON links(target);
                 CREATE INDEX links_src ON links(src_id);",
            )
            .map_err(db_err)?;
            conn.execute("INSERT OR REPLACE INTO meta(key, value) VALUES('schema', ?1)", [SCHEMA_VERSION]).map_err(db_err)?;
        }
        Ok(Self { conn, last_sync: None, dirty: true })
    }

    /// Note that the vault changed, so the next query re-syncs first.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Re-sync if something changed or the last sync is a little old (this
    /// also picks up edits made outside the app, e.g. in Obsidian).
    pub fn ensure_fresh(&mut self, vault: &Vault) -> Result<()> {
        if self.dirty || self.last_sync.is_none_or(|t| t.elapsed() > RESYNC_AFTER) {
            self.sync(vault)?;
        }
        Ok(())
    }

    /// Bring the index in line with the files on disk. Only notes whose
    /// mtime or size changed are re-read.
    pub fn sync(&mut self, vault: &Vault) -> Result<usize> {
        let files = vault.md_files();
        let mut known: HashMap<String, (i64, i64, i64)> = HashMap::new();
        {
            let mut stmt = self.conn.prepare("SELECT path, id, mtime, size FROM notes").map_err(db_err)?;
            let rows = stmt
                .query_map([], |r| Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?, r.get(3)?))))
                .map_err(db_err)?;
            for row in rows {
                let (path, v) = row.map_err(db_err)?;
                known.insert(path, v);
            }
        }
        let tx = self.conn.transaction().map_err(db_err)?;
        let mut changed = 0;
        for (path, mtime, size) in &files {
            let existing = known.remove(path);
            if existing.is_some_and(|(_, m, s)| m == *mtime && s == *size) {
                continue;
            }
            let Ok(text) = vault.read_note(path) else { continue }; // unreadable or too large
            let text: String = text.chars().filter(|c| *c != '\u{2}' && *c != '\u{3}').collect();
            let title = title_of(path, &text);
            let text = if is_loot(path) { String::new() } else { text };
            let id = match existing {
                Some((id, _, _)) => {
                    tx.execute(
                        "UPDATE notes SET title=?1, mtime=?2, size=?3 WHERE id=?4",
                        params![title, mtime, size, id],
                    )
                    .map_err(db_err)?;
                    tx.execute("DELETE FROM fts WHERE rowid=?1", [id]).map_err(db_err)?;
                    tx.execute("DELETE FROM links WHERE src_id=?1", [id]).map_err(db_err)?;
                    id
                }
                None => {
                    tx.execute(
                        "INSERT INTO notes(path, stem, title, box, mtime, size) VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
                        params![path, stem(path).to_lowercase(), title, box_of(path), mtime, size],
                    )
                    .map_err(db_err)?;
                    tx.last_insert_rowid()
                }
            };
            tx.execute("INSERT INTO fts(rowid, title, body) VALUES(?1, ?2, ?3)", params![id, title, text])
                .map_err(db_err)?;
            for (target, line) in extract_links(&text) {
                tx.execute("INSERT INTO links(src_id, target, line) VALUES(?1, ?2, ?3)", params![id, target, line])
                    .map_err(db_err)?;
            }
            changed += 1;
        }
        for (_, (id, _, _)) in known {
            tx.execute("DELETE FROM notes WHERE id=?1", [id]).map_err(db_err)?;
            tx.execute("DELETE FROM fts WHERE rowid=?1", [id]).map_err(db_err)?;
            tx.execute("DELETE FROM links WHERE src_id=?1", [id]).map_err(db_err)?;
            changed += 1;
        }
        tx.commit().map_err(db_err)?;
        self.last_sync = Some(Instant::now());
        self.dirty = false;
        Ok(changed)
    }
}
