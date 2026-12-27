//! Box workspaces: `boxes/<Name>/{box.md, timeline.md, loot.md, services/, scans/}`.
//!
//! `box.md` frontmatter is the source of truth for box metadata. The timeline
//! is append-only from the app's side (you can still edit it by hand).
//!
//! - `model`: types and where a box's files live
//! - `meta`: box.md frontmatter ↔ `BoxMeta`, validated
//! - `store`: create, read, update, delete (to the vault trash)
//! - `timeline`: dated entries
//! - `retro`: the retrospective note and its playbook lessons
//! - `hosts`: the `/etc/hosts` command
//! - `profile`: the variables the box's profile supplies
//! - `services`: the service notes under services/
//! - `scans`: raw output notes under scans/

mod hosts;
mod meta;
mod model;
mod profile;
mod retro;
mod scans;
mod services;
mod store;
#[cfg(test)]
mod tests;
mod timeline;

pub use hosts::host_names;
pub use model::{findings_path, services_dir, BoxMeta, BoxPatch, BoxView, LogKind, NewBox};
// The other choice types are part of the API through BoxMeta's fields; only tests name them directly.
#[allow(unused_imports)]
pub use model::{Difficulty, Os, Phase, Profile};
pub use profile::profile_vars;
pub use retro::playbook_changes;
pub use scans::save_scan_note;
pub use services::{create as create_service, list as list_services, read as read_service, upsert as upsert_service, ServiceSummary};
pub use store::{create, delete, get, list_names, update};
pub use timeline::{append, entries as timeline_entries, entry, is_lead, log, tally as tally_timeline, TimelineTally};
