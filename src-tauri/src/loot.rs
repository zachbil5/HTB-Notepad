//! Structured loot stored as plain markdown in `boxes/<Name>/loot.md`:
//!
//! ```markdown
//! ## Credentials
//! | Service | Username | Password / Hash | Source |
//! |---|---|---|---|
//! | ssh | bob | hunter2 | config.php |
//!
//! ## Users
//! - bob
//!
//! ## Hashes
//! | User | Hash | Type | Cracked |
//! |---|---|---|---|
//!
//! ## Flags
//! - user: ...
//! - root: ...
//! ```
//!
//! Only these blocks are rewritten; any other text in the file is kept.
//! loot.md is git-ignored by the vault's .gitignore and never copied into
//! the timeline.
//!
//! - `model`: types and value cleaning
//! - `doc`: loot.md ↔ `Loot`
//! - `store`: get and save

mod doc;
mod model;
mod store;
#[cfg(test)]
mod tests;

pub use model::{Loot, LootTally, LootView};
// Row types are part of the API through `Loot`'s fields; only tests name them directly.
#[allow(unused_imports)]
pub use model::{Credential, HashEntry};
pub use store::{get, save, tally};
#[cfg(fuzzing)]
pub(crate) use doc::{parse as parse_doc, render as render_doc};
