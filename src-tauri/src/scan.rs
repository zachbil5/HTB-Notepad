//! nmap output parsing (XML, normal and grepable formats).
//!
//! Scan content is attacker-influenced (banners, hostnames, HTTP titles), so
//! every field is validated or sanitized here before it reaches the vault
//! (docs/security.md#parsing). XML gets no DTDs, no entities and no external
//! resolution: any DOCTYPE but nmap's own bare `<!DOCTYPE nmaprun>` is refused.
//!
//! - `model`: result types and field cleaning
//! - `xml`: -oX
//! - `plain`: -oN and -oG

mod model;
mod plain;
mod xml;
#[cfg(test)]
mod tests;

use crate::error::{AppError, Result};

use model::merge;
pub use model::{normalise, Host, ScanPreview, Service};
use plain::{parse_grepable, parse_normal};
use xml::parse_xml;

pub const MAX_SCAN_BYTES: usize = 20 * 1024 * 1024;

/// Detect the format, parse, and merge hosts. Errors if no open port was found.
pub fn parse(text: &str) -> Result<ScanPreview> {
    if text.len() > MAX_SCAN_BYTES {
        return Err(AppError::Rejected(format!("scan is larger than {} MB", MAX_SCAN_BYTES >> 20)));
    }
    let t = text.trim_start_matches('\u{feff}').trim_start();
    let (format, hosts) = if t.starts_with('<') {
        ("xml", parse_xml(t)?)
    } else if text.lines().any(|l| l.starts_with("Host: ") && l.contains("Ports: ")) {
        ("grepable", parse_grepable(text))
    } else {
        ("normal", parse_normal(text))
    };
    let hosts = merge(hosts);
    if hosts.iter().all(|h| h.services.is_empty()) {
        return Err(AppError::Rejected(
            "no open ports found: paste nmap normal (-oN), grepable (-oG) or XML (-oX) output".into(),
        ));
    }
    Ok(ScanPreview { format, hosts })
}

