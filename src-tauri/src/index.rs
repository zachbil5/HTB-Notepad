//! Search and link index: SQLite + FTS5 in `<vault>/.index/index.db`.
//!
//! The markdown files are the source of truth; this is a cache that can be
//! deleted at any time and is rebuilt incrementally by comparing each note's
//! mtime and size. Queries are always parameterised, and user search text is
//! turned into quoted FTS5 terms, never passed through as query syntax.
//!
//! - `store`: the database and keeping it in sync
//! - `query`: search, backlinks, technique usage, link resolution
//! - `links`: finding and normalizing wikilinks

mod links;
#[cfg(fuzzing)]
pub(crate) use links::extract_links;
mod query;
mod store;
#[cfg(test)]
mod tests;

pub use query::{Backlink, SearchHit, TechniqueUsage};
pub use store::Index;
