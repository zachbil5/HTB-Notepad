//! Questions asked of the index: full-text search, backlinks, technique
//! usage and resolving a wikilink to a note.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use crate::error::Result;

use super::links::normalize_target;
use super::store::{db_err, stem, Index};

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
