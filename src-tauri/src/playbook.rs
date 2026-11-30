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
//! hint: Which page did you look at first?
//! hint: Response headers and page source often name the framework.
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
//! - `coverage`: what a box hasn't tried yet
//! - `edit`: saving your own command into a step
//! - `hints`: adding the starter hints to playbooks you already have
//! - `promote`: retrospective lessons into playbook steps or hints
//! - `lines`: inserting lines while keeping a file's bytes
//! - `usage`: which playbooks a box worked through

mod coverage;
mod edit;
mod guide;
mod hints;
mod lines;
mod parse;
mod progress;
mod promote;
mod usage;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod hint_tests;
#[cfg(test)]
mod coverage_tests;
#[cfg(test)]
mod promote_tests;

pub use edit::set_step_command;
pub use guide::{guide, profile_vars, Guide};
pub use hints::add_starter_hints;
pub use parse::slug;
pub use progress::{reveal_hint, set_step_state, StepState};
pub use promote::{lessons, promote, Lessons};
pub use usage::{usage, PlaybookUsage};
#[cfg(test)]
pub(crate) use parse::load_all;
#[cfg(fuzzing)]
pub(crate) use parse::parse;
