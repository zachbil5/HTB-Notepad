//! Vault filesystem access. All paths from the frontend are vault-relative,
//! '/'-separated strings that are validated component by component and never
//! allowed to traverse links (DESIGN §6.4: the webview gets no raw fs access).
//!
//! - `path`: name rules and link detection
//! - `store`: the open vault (resolve, read, write, create)
//! - `tree`: the sidebar folder tree
//! - `atomic`: crash-safe writes
//! - `trash`: deleting by moving to `.trash/`

mod atomic;
mod path;
mod store;
mod trash;
mod tree;
#[cfg(test)]
mod tests;

pub use atomic::atomic_write;
pub use path::{is_link, validate_component};
pub use store::{Vault, MAX_NOTE_BYTES, TECHNIQUES_DIR};
pub use tree::Entry;
