//! Search and link index: SQLite + FTS5 in `<vault>/.index/index.db`.
//!
//! The markdown files are the source of truth; this is a cache that can be
//! deleted at any time and is rebuilt incrementally by comparing each note's
//! mtime and size. Queries are always parameterised, and user search text is
//! turned into quoted FTS5 terms, never passed through as query syntax.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::time::{Duration, Instant};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::error::{AppError, Result};
use crate::markdown::{heading, CodeBlocks};
use crate::vault::{is_link, Vault};

const SCHEMA_VERSION: &str = "2"; // 2: loot.md indexed by title only
const RESYNC_AFTER: Duration = Duration::from_secs(2);
const MAX_TERMS: usize = 10;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub path: String,
    pub title: String,
    pub box_name: Option<String>,
    /// Matched text with \u{2} ... \u{3} around highlighted terms.
    pub snippet: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backlink {
    pub path: String,
    pub title: String,
    pub box_name: Option<String>,
    /// The line containing the link, for context.
    pub line: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TechniqueUsage {
    pub path: String,
    pub title: String,
    /// Boxes with at least one note linking to this technique.
    pub boxes: Vec<String>,
}

pub struct Index {
    conn: Connection,
    last_sync: Option<Instant>,
    dirty: bool,
}

fn db_err(e: rusqlite::Error) -> AppError {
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

fn stem(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.strip_suffix(".md").or_else(|| file.strip_suffix(".MD")).unwrap_or(file)
}

/// Canonical form of a link target: `[[Folder/Name#Heading|alias]]` → "folder/name".
pub fn normalize_target(t: &str) -> String {
    let t = t.split('|').next().unwrap_or("");
    let t = t.split('#').next().unwrap_or("");
    let t = t.trim().replace('\\', "/");
    let t = t.trim_start_matches('/');
    let t = t.strip_suffix(".md").unwrap_or(t);
    t.to_lowercase()
}

/// Wikilinks in a note (outside code fences), with the line they're on.
pub fn extract_links(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut code = CodeBlocks::default();
    for line in text.lines() {
        if code.in_code(line) {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("[[") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("]]") else { break };
            let target = normalize_target(&after[..end]);
            if !target.is_empty() && target.len() <= 200 && !out.iter().any(|(t, _)| *t == target) {
                let context: String = line.trim().chars().take(200).collect();
                out.push((target, context));
            }
            rest = &after[end + 2..];
        }
    }
    out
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

/// User text → FTS5 query of quoted prefix terms (all must match).
fn fts_query(q: &str) -> Option<String> {
    let terms: Vec<String> = q
        .split_whitespace()
        .map(|w| w.chars().filter(|c| !c.is_control()).collect::<String>())
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .take(MAX_TERMS)
        .map(|w| format!("\"{}\"*", w.replace('"', "\"\"")))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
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

    pub fn search(&self, q: &str, limit: usize) -> Result<Vec<SearchHit>> {
        let Some(query) = fts_query(q) else { return Ok(Vec::new()) };
        let mut stmt = self
            .conn
            .prepare(
                "SELECT n.path, n.title, n.box, snippet(fts, 1, char(2), char(3), '…', 14)
                 FROM fts JOIN notes n ON n.id = fts.rowid
                 WHERE fts MATCH ?1 ORDER BY bm25(fts, 6.0, 1.0) LIMIT ?2",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![query, limit as i64], |r| {
                Ok(SearchHit { path: r.get(0)?, title: r.get(1)?, box_name: r.get(2)?, snippet: r.get(3)? })
            })
            .map_err(db_err)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db_err)
    }

    /// Notes that link to `path` by name (`[[Name]]`) or by path (`[[folder/Name]]`).
    pub fn backlinks(&self, path: &str) -> Result<Vec<Backlink>> {
        let by_name = stem(path).to_lowercase();
        let by_path = path.strip_suffix(".md").unwrap_or(path).to_lowercase();
        let mut stmt = self
            .conn
            .prepare(
                "SELECT n.path, n.title, n.box, MIN(l.line) FROM links l JOIN notes n ON n.id = l.src_id
                 WHERE (l.target = ?1 OR l.target = ?2) AND n.path != ?3
                 GROUP BY n.id ORDER BY n.box, n.path LIMIT 300",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![by_name, by_path, path], |r| {
                Ok(Backlink { path: r.get(0)?, title: r.get(1)?, box_name: r.get(2)?, line: r.get(3)? })
            })
            .map_err(db_err)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db_err)
    }

    /// For every note in techniques/: which boxes link to it, and how many
    /// notes mention it in total. Most-used first.
    pub fn technique_usage(&self) -> Result<Vec<TechniqueUsage>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT t.path, t.title, n.box
                 FROM notes t
                 LEFT JOIN links l ON l.target = t.stem OR l.target = lower(substr(t.path, 1, length(t.path) - 3))
                 LEFT JOIN notes n ON n.id = l.src_id AND n.id != t.id
                 WHERE t.path LIKE ?1 || '/%'",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map([crate::vault::TECHNIQUES_DIR], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?))
            })
            .map_err(db_err)?;
        let mut out: Vec<TechniqueUsage> = Vec::new();
        for row in rows {
            let (path, title, bx) = row.map_err(db_err)?;
            let entry = match out.iter_mut().position(|t| t.path == path) {
                Some(i) => &mut out[i],
                None => {
                    out.push(TechniqueUsage { path, title, boxes: Vec::new() });
                    out.last_mut().expect("just pushed")
                }
            };
            if let Some(b) = bx {
                if !entry.boxes.contains(&b) {
                    entry.boxes.push(b);
                }
            }
        }
        for t in &mut out {
            t.boxes.sort_by_key(|b| b.to_lowercase());
        }
        out.sort_by(|a, b| b.boxes.len().cmp(&a.boxes.len()).then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase())));
        Ok(out)
    }

    /// Find the note a wikilink points at; shortest path wins on name clashes.
    pub fn resolve(&self, target: &str) -> Result<Option<String>> {
        let t = normalize_target(target);
        if t.is_empty() {
            return Ok(None);
        }
        let sql = if t.contains('/') {
            "SELECT path FROM notes WHERE lower(path) = ?1 || '.md' LIMIT 1"
        } else {
            "SELECT path FROM notes WHERE stem = ?1 ORDER BY length(path), path LIMIT 1"
        };
        self.conn.query_row(sql, [t], |r| r.get(0)).optional().map_err(db_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Vault, Index) {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        v.create_folder("", "techniques").unwrap();
        v.create_folder("", "boxes").unwrap();
        v.create_folder("boxes", "Lame").unwrap();
        v.create_file("techniques/SUID abuse.md", "# SUID abuse\n\nFind binaries with the setuid bit.\n").unwrap();
        v.create_file(
            "boxes/Lame/box.md",
            "---\nip: 10.10.10.3\n---\n# Lame\n\nUsed [[SUID abuse]] and [[techniques/SUID abuse|again]].\n```\n[[not a link]]\n```\nSamba was old.\n",
        )
        .unwrap();
        let mut idx = Index::open(&v).unwrap();
        idx.sync(&v).unwrap();
        (dir, v, idx)
    }

    #[test]
    fn links_are_extracted_outside_code() {
        let links = extract_links("a [[One]] b [[two#h|alias]] [[One]]\n```\n[[x]]\n```\n[[ Dir\\Three.md ]]");
        let targets: Vec<_> = links.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(targets, ["one", "two", "dir/three"]);

        // Pasted output is stored in a longer fence that may hold ``` lines;
        // links inside it are still code (regression: the old toggle closed early).
        let pasted = crate::markdown::fenced("", "```
[[inside]]
```");
        let links = extract_links(&format!("{pasted}
[[after]]"));
        let targets: Vec<_> = links.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(targets, ["after"]);
    }

    #[test]
    fn search_finds_and_highlights() {
        let (_d, _v, idx) = setup();
        let hits = idx.search("samba", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].path, "boxes/Lame/box.md");
        assert_eq!(hits[0].box_name.as_deref(), Some("Lame"));
        assert!(hits[0].snippet.contains("\u{2}Samba\u{3}"), "{}", hits[0].snippet);
        // IPs and prefixes work; FTS syntax in user input is neutralised.
        assert_eq!(idx.search("10.10.10.3", 10).unwrap().len(), 1);
        assert_eq!(idx.search("setu", 10).unwrap().len(), 1);
        for q in ["\"", "NEAR(", "a OR", "*", "title:x", "-", "); DROP TABLE notes; --"] {
            assert!(idx.search(q, 10).is_ok(), "{q:?} should not error");
        }
    }

    #[test]
    fn backlinks_and_resolve() {
        let (_d, _v, idx) = setup();
        let bl = idx.backlinks("techniques/SUID abuse.md").unwrap();
        assert_eq!(bl.len(), 1, "both link forms from one note count once");
        assert_eq!(bl[0].path, "boxes/Lame/box.md");
        assert!(bl[0].line.contains("[[SUID abuse]]"));
        assert_eq!(idx.resolve("suid ABUSE").unwrap().as_deref(), Some("techniques/SUID abuse.md"));
        assert_eq!(idx.resolve("techniques/SUID abuse").unwrap().as_deref(), Some("techniques/SUID abuse.md"));
        assert_eq!(idx.resolve("not a link").unwrap(), None);
    }

    #[test]
    fn technique_usage_counts_boxes() {
        let (_d, v, mut idx) = setup();
        v.create_file("techniques/Kerberoasting.md", "# Kerberoasting\n").unwrap();
        v.create_folder("boxes", "Active").unwrap();
        v.create_file("boxes/Active/box.md", "# Active\n\n[[SUID abuse]] was not needed; [[Kerberoasting]] was.\n").unwrap();
        v.create_file("boxes/Active/timeline.md", "# t\n\n[[Kerberoasting]]\n").unwrap();
        v.create_file("Welcome.md", "# Welcome\n\n[[SUID abuse]]\n").unwrap();
        idx.sync(&v).unwrap();
        let usage = idx.technique_usage().unwrap();
        let summary: Vec<(&str, Vec<&str>)> =
            usage.iter().map(|t| (t.title.as_str(), t.boxes.iter().map(String::as_str).collect())).collect();
        assert_eq!(summary, [("SUID abuse", vec!["Active", "Lame"]), ("Kerberoasting", vec!["Active"])]);
    }

    #[test]
    fn loot_is_not_searchable() {
        let (_d, v, mut idx) = setup();
        v.create_file(
            "boxes/Lame/loot.md",
            "# Lame · Loot

| smb | makis | Hunter2Secret | share |

See [[SUID abuse]].
",
        )
        .unwrap();
        idx.sync(&v).unwrap();
        assert!(idx.search("Hunter2Secret", 10).unwrap().is_empty());
        assert!(idx.search("makis", 10).unwrap().is_empty());
        let titles: Vec<_> = idx.search("loot", 10).unwrap().into_iter().map(|h| (h.path, h.snippet)).collect();
        assert!(titles.iter().all(|(_, snip)| !snip.contains("Hunter2")), "{titles:?}");
        assert!(idx.backlinks("techniques/SUID abuse.md").unwrap().iter().all(|b| !b.path.ends_with("loot.md")));
    }

    #[test]
    fn incremental_sync() {
        let (_d, v, mut idx) = setup();
        assert_eq!(idx.sync(&v).unwrap(), 0, "nothing changed");
        v.write_note("techniques/SUID abuse.md", "# SUID abuse\n\nNow mentions capabilities too.\n").unwrap();
        v.create_file("techniques/Kerberoasting.md", "# Kerberoasting\n").unwrap();
        assert_eq!(idx.sync(&v).unwrap(), 2);
        assert_eq!(idx.search("capabilities", 5).unwrap().len(), 1);
        std::fs::remove_file(v.root().join("techniques/Kerberoasting.md")).unwrap();
        idx.sync(&v).unwrap();
        assert!(idx.search("kerberoasting", 5).unwrap().is_empty());
        assert!(v.tree().unwrap().iter().all(|e| !matches!(e, crate::vault::Entry::Dir { name, .. } if name == ".index")));
    }
}
