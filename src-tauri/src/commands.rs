//! IPC surface (docs/security.md#webview-hardening). Each command only checks input, calls one
//! feature function and converts errors (docs/development.md#thin-edges). Every command is also
//! allowlisted in build.rs, capabilities/main.json, isolation/index.js and
//! src/lib/api/commands.ts; the `command_lists_agree` test checks they match.

pub mod boxes;
pub mod drills;
pub mod evidence;
pub mod export;
pub mod findings;
pub mod guide;
pub mod loot;
pub mod scan;
pub mod search;
mod state;
pub mod summary;
#[cfg(test)]
mod tests;
pub mod vault;

pub use state::AppState;
