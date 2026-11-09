//! Scan results and the cleaning every field goes through, whichever format
//! it came from: service names, protocols, banners and hostnames.

use serde::Serialize;

use crate::text;
use crate::validate;

const MAX_SERVICES: usize = 2_000;
const MAX_HOSTS: usize = 256;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub port: u16,
    pub proto: String,
    pub service: String,
    pub product: String,
    pub version: String,
    pub extra: String,
}

impl Service {
    /// "Apache httpd 2.4.41 (Ubuntu)" style summary, already sanitized.
    pub fn banner(&self) -> String {
        [&self.product, &self.version, &self.extra]
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub ip: Option<String>,
    pub hostnames: Vec<String>,
    pub services: Vec<Service>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanPreview {
    pub format: &'static str,
    pub hosts: Vec<Host>,
}

/// Banner text: strip escapes, control, invisible and backtick characters,
/// collapse whitespace and cap the length.
pub(super) fn clean(s: &str, max: usize) -> String {
    let s = text::one_line(s, usize::MAX).replace('`', "");
    text::collapse_whitespace(&s).chars().take(max).collect()
}

/// nmap service names: lowercase [a-z0-9_-], "ssl/http" and tunnel=ssl → "https".
pub(super) fn service_name(name: &str, tunnel: &str) -> String {
    let mut n = name.trim().trim_end_matches('?').to_ascii_lowercase();
    let mut ssl = tunnel.eq_ignore_ascii_case("ssl");
    if let Some(rest) = n.strip_prefix("ssl/") {
        n = rest.to_string();
        ssl = true;
    }
    let mut n: String = n
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '-' })
        .take(32)
        .collect();
    while n.contains("--") {
        n = n.replace("--", "-");
    }
    n = n.trim_matches('-').to_string();
    if n.is_empty() {
        n = "unknown".into();
    }
    if ssl && n == "http" {
        n = "https".into();
    }
    n
}

/// Apply the same normalisation to a service read back from a (possibly
/// hand-edited) note as to one parsed from a scan.
pub fn normalise(s: Service) -> Option<Service> {
    Some(Service {
        port: s.port,
        proto: proto(&s.proto)?,
        service: service_name(&s.service, ""),
        product: clean(&s.product, 120),
        version: clean(&s.version, 80),
        extra: clean(&s.extra, 120),
    })
}

pub(super) fn proto(p: &str) -> Option<String> {
    let p = p.trim().to_ascii_lowercase();
    matches!(p.as_str(), "tcp" | "udp" | "sctp").then_some(p)
}

pub(super) fn add_hostname(host: &mut Host, name: &str) {
    if let Ok(h) = validate::hostname(name) {
        if !host.hostnames.contains(&h) && host.hostnames.len() < 16 {
            host.hostnames.push(h);
        }
    }
}

/// Merge entries for the same host (e.g. several scans pasted together) and
/// drop duplicate ports, keeping the most detailed banner.
pub(super) fn merge(hosts: Vec<Host>) -> Vec<Host> {
    let mut out: Vec<Host> = Vec::new();
    let mut total = 0;
    for h in hosts {
        let idx = out.iter().position(|o| {
            (o.ip.is_some() && o.ip == h.ip) || (o.ip.is_none() && h.ip.is_none() && o.hostnames == h.hostnames)
        });
        let target = match idx {
            Some(i) => &mut out[i],
            None if out.len() < MAX_HOSTS => {
                out.push(Host { ip: h.ip.clone(), ..Default::default() });
                out.last_mut().expect("just pushed")
            }
            None => break,
        };
        for name in &h.hostnames {
            add_hostname(target, name);
        }
        for s in h.services {
            match target.services.iter_mut().find(|e| e.port == s.port && e.proto == s.proto) {
                Some(e) if s.banner().len() > e.banner().len() => *e = s,
                Some(_) => {}
                None if total < MAX_SERVICES => {
                    total += 1;
                    target.services.push(s);
                }
                None => {}
            }
        }
    }
    for h in &mut out {
        h.services.sort_by(|a, b| (a.port, &a.proto).cmp(&(b.port, &b.proto)));
    }
    out.retain(|h| !h.services.is_empty());
    out
}
