//! Other tools' output as evidence (docs/features.md#tool-output-as-evidence). nmap is parsed into
//! services (`scan`); everything else (dig, gobuster, enum4linux…) is kept
//! verbatim in a fenced note and linked from the box or a service note. The
//! one value taken out of it is hostnames from DNS records, and only the ones
//! the user ticks.
//!
//! - `note`: the stored note and the link line (pure)
//! - `dns`: suggested hostnames from dig / AXFR output (pure)
//! - `store`: preview and add on a vault

mod dns;
mod note;
mod store;
#[cfg(test)]
mod tests;

// The pure parts are also called by the fuzz targets (lib.rs `fuzz_api`).
#[cfg_attr(not(fuzzing), allow(unused_imports))]
pub use dns::suggest;
#[cfg_attr(not(fuzzing), allow(unused_imports))]
pub use note::{link_into, note_doc};
pub use store::{add, preview, EvidenceInput, EvidencePreview, EvidenceResult, Source};
