//! Playbooks: markdown files in `playbooks/` whose `## headings` are steps.
//!
//! ````markdown
//! ---
//! type: playbook
//! id: web
//! services: [http, https]
//! ports: [80, 443]
//! ---
//! # Web service
//!
//! ## What is the site built with?
//! why: Versions point you at documentation and known issues.
//! learn: [owasp-wstg, hacktricks]
//!
//! ```bash
//! your command, with {{IP}} {{DOMAIN}} {{PORT}} ...
//! ```
//! ````
//!
//! Service playbooks match on `services` / `ports`; phase playbooks match on
//! `phases` (and optionally `os`). Step progress is stored in the note it
//! applies to (a service note or box.md) under `steps:`.
//!
//! - `parse`: reading playbook files
//! - `progress`: step state stored in notes
//! - `guide`: the side-panel guide for the open note
//! - `edit`: saving your own command into a step
//! - `usage`: which playbooks a box worked through

mod edit;
mod guide;
mod parse;
mod progress;
mod usage;
#[cfg(test)]
mod tests;

pub use edit::set_step_command;
pub use guide::{guide, profile_vars, Guide};
pub use progress::{set_step_state, StepState};
pub use usage::{usage, PlaybookUsage};
#[cfg(test)]
pub(crate) use parse::load_all;
#[cfg(fuzzing)]
pub(crate) use parse::parse;
