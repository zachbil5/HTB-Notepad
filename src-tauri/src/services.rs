//! Service notes (`boxes/<Name>/services/<port>-<service>.md`) and importing
//! nmap results into a box.

use serde::Serialize;

use crate::boxes::{self, BoxPatch};
use crate::clock::Moment;
use crate::error::{AppError, Result};
use crate::frontmatter::{self, Frontmatter, Value};
use crate::scan::{self, Host, Service};
use crate::vault::{Vault, MAX_NOTE_BYTES};
use crate::{markdown, text};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceSummary {
    pub path: String,
    pub port: u16,
    pub proto: String,
    pub service: String,
    pub banner: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub host: Option<String>,
    pub created: usize,
    pub updated: usize,
    pub scan_note: Option<String>,
}

/// Read one service note's frontmatter; `None` if it isn't a service note.
pub fn read(vault: &Vault, path: &str) -> Option<ServiceSummary> {
    let doc = vault.read_note(path).ok()?;
    let (fm, _) = frontmatter::split(&doc).ok()?;
    let fm = fm?;
    if fm.text("type") != "service" {
        return None;
    }
    let service = Service {
        port: fm.text("port").to_string().parse().ok()?,
        proto: fm.text("proto").to_string(),
        service: fm.text("service").to_string(),
        product: fm.text("product").to_string(),
        version: fm.text("version").to_string(),
        extra: fm.text("extra").to_string(),
    };
    // Hand-edited values are re-normalised the same way scan input is.
    let clean = scan::normalise(service)?;
    Some(ServiceSummary {
        path: path.to_string(),
        port: clean.port,
        proto: clean.proto.clone(),
        service: clean.service.clone(),
        banner: clean.banner(),
    })
}

pub fn list(vault: &Vault, box_name: &str) -> Vec<ServiceSummary> {
    let mut out: Vec<ServiceSummary> =
        vault.list_md(&boxes::services_dir(box_name)).iter().filter_map(|p| read(vault, p)).collect();
    out.sort_by(|a, b| (a.port, &a.proto).cmp(&(b.port, &b.proto)));
    out
}

fn write_fields(fm: &mut Frontmatter, s: &Service) {
    let v = |x: &str| Value::Scalar(x.to_string());
    fm.set("type", v("service"));
    fm.set("port", v(&s.port.to_string()));
    fm.set("proto", v(&s.proto));
    fm.set("service", v(&s.service));
    fm.set("product", v(&s.product));
    fm.set("version", v(&s.version));
    fm.set("extra", v(&s.extra));
}

/// Create or update the note for one service. Existing notes keep their
/// body text and step progress; only the scan fields are refreshed.
/// Returns true when a new note was created.
fn upsert(vault: &Vault, box_name: &str, existing: &[ServiceSummary], s: &Service) -> Result<bool> {
    if let Some(found) = existing.iter().find(|e| e.port == s.port && e.proto == s.proto) {
        let doc = vault.read_note(&found.path)?;
        let (fm, body) = frontmatter::split(&doc).map_err(AppError::Rejected)?;
        let mut fm = fm.unwrap_or_default();
        write_fields(&mut fm, s);
        vault.write_note(&found.path, &format!("{}{}", frontmatter::serialize(&fm), body))?;
        return Ok(false);
    }
    create_note(vault, box_name, s)?;
    Ok(true)
}

/// A new service note: the scan fields, a heading and an empty Notes
/// section. Returns its path.
fn create_note(vault: &Vault, box_name: &str, s: &Service) -> Result<String> {
    let mut fm = Frontmatter::default();
    write_fields(&mut fm, s);
    let banner = s.banner();
    let banner = if banner.is_empty() { "_No version detected._".to_string() } else { format!("`{banner}`") };
    let doc = format!(
        "{}\n# {}/{} · {}\n\n{banner}\n\n## Notes\n\n",
        frontmatter::serialize(&fm),
        s.port,
        s.proto,
        s.service
    );
    let dir = boxes::services_dir(box_name);
    let mut path = format!("{dir}/{}-{}.md", s.port, s.service);
    if s.proto != "tcp" {
        path = format!("{dir}/{}-{}-{}.md", s.port, s.proto, s.service);
    }
    vault.create_file(&path, &doc)?;
    Ok(path)
}

fn ensure_services_dir(vault: &Vault, box_name: &str) -> Result<()> {
    if !vault.dir_exists(&boxes::services_dir(box_name)) {
        vault.create_folder(&format!("boxes/{box_name}"), "services")?;
    }
    Ok(())
}

/// Add a service by hand, without a scan (DESIGN §5.9): the same note an
/// import would create, with no banner, and a timeline entry. Input is
/// cleaned exactly like scan input; a port/protocol that already has a note
/// is refused rather than overwritten.
pub fn add(vault: &Vault, box_name: &str, port: u16, proto: &str, service: &str) -> Result<ServiceSummary> {
    let bx = boxes::get(vault, box_name)?;
    if port == 0 {
        return Err(AppError::Rejected("port must be 1 to 65535".into()));
    }
    if service.trim().is_empty() {
        return Err(AppError::Rejected("a service name is required".into()));
    }
    let raw = Service { port, proto: proto.into(), service: service.into(), product: String::new(), version: String::new(), extra: String::new() };
    let s = scan::normalise(raw).ok_or_else(|| AppError::Rejected("protocol must be tcp, udp or sctp".into()))?;
    let name = bx.meta.name.as_str();
    if let Some(e) = list(vault, name).into_iter().find(|e| e.port == s.port && e.proto == s.proto) {
        return Err(AppError::Exists(format!("{}/{} already has a note ({})", s.port, s.proto, e.service)));
    }
    ensure_services_dir(vault, name)?;
    let path = create_note(vault, name, &s)?;
    let text = format!("Added service `{}/{}` {} by hand.", s.port, s.proto, s.service);
    boxes::append(vault, &bx.timeline, name, &boxes::entry(bx.meta.phase, "service", &text))?;
    read(vault, &path).ok_or_else(|| AppError::Other(format!("{path}: written but not readable")))
}

/// Pick the host from a scan that belongs to this box.
fn choose_host<'a>(hosts: &'a [Host], box_ip: Option<&str>) -> Result<&'a Host> {
    if let Some(ip) = box_ip {
        if let Some(h) = hosts.iter().find(|h| h.ip.as_deref() == Some(ip)) {
            return Ok(h);
        }
        if let [only] = hosts {
            return match &only.ip {
                Some(other) => Err(AppError::Rejected(format!(
                    "this scan is for {other}, but the box IP is {ip}. Update the box IP first if it changed"
                ))),
                None => Ok(only),
            };
        }
        return Err(AppError::Rejected(format!("none of the scanned hosts is {ip}")));
    }
    match hosts {
        [only] => Ok(only),
        _ => Err(AppError::Rejected(format!(
            "scan contains {} hosts; set the box IP so the right one can be picked",
            hosts.len()
        ))),
    }
}

/// Import nmap output into a box: service notes, a raw-scan note and a
/// timeline entry. `source` labels where the output came from.
pub fn import(vault: &Vault, box_name: &str, raw: &str, source: &str) -> Result<ImportResult> {
    let preview = scan::parse(raw)?;
    let mut bx = boxes::get(vault, box_name)?;
    let host = choose_host(&preview.hosts, bx.meta.ip.as_deref())?;

    if bx.meta.ip.is_none() {
        if let Some(ip) = &host.ip {
            bx = boxes::update(vault, &bx.meta.name, BoxPatch { ip: Some(ip.clone()), ..Default::default() })?;
        }
    }

    ensure_services_dir(vault, &bx.meta.name)?;
    let existing = list(vault, &bx.meta.name);
    let (mut created, mut updated) = (0, 0);
    for s in &host.services {
        if upsert(vault, &bx.meta.name, &existing, s)? {
            created += 1;
        } else {
            updated += 1;
        }
    }

    // Keep the raw output for reference (sanitized, fenced).
    let stamp = Moment::now();
    let body = markdown::fenced("", text::sanitize(raw).trim_end());
    let scan_note = if body.len() + 512 < MAX_NOTE_BYTES as usize {
        let scans = format!("boxes/{}/scans", bx.meta.name);
        if !vault.dir_exists(&scans) {
            vault.create_folder(&format!("boxes/{}", bx.meta.name), "scans")?;
        }
        let doc = format!("# nmap · {}\n\nSource: {source} ({} format)\n\n{body}\n", stamp.minute(), preview.format);
        let base = format!("{scans}/{}-nmap", stamp.file_stamp());
        let mut saved = None;
        for n in 1..=50 {
            let path = if n == 1 { format!("{base}.md") } else { format!("{base}-{n}.md") };
            match vault.create_file(&path, &doc) {
                Ok(()) => {
                    saved = Some(path);
                    break;
                }
                Err(AppError::Exists(_)) => continue,
                Err(e) => return Err(e),
            }
        }
        saved
    } else {
        None
    };

    let list: Vec<String> = host.services.iter().map(|s| format!("`{}/{}` {}", s.port, s.proto, s.service)).collect();
    let raw_link = scan_note
        .as_deref()
        .map(|p| format!(" Raw output: [[{}]].", p.trim_end_matches(".md")))
        .unwrap_or_else(|| " Raw output too large to keep.".into());
    let text = format!(
        "Imported nmap scan from {source}: {}. {created} new, {updated} updated.{raw_link}",
        list.join(", ")
    );
    boxes::append(vault, &bx.timeline, &bx.meta.name, &boxes::entry(bx.meta.phase, "scan", &text))?;

    Ok(ImportResult { host: host.ip.clone(), created, updated, scan_note })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxes::{Difficulty, NewBox, Os, Profile};
    use std::collections::BTreeMap;

    fn setup(ip: &str) -> (tempfile::TempDir, Vault) {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        boxes::create(
            &v,
            NewBox {
                name: "Lame".into(),
                ip: ip.into(),
                domain: String::new(),
                hosts: vec![],
                os: Os::Linux,
                difficulty: Difficulty::Easy,
                profile: Profile::Parrot,
                vars: BTreeMap::new(),
            },
        )
        .unwrap();
        (dir, v)
    }

    const SCAN: &str = "Nmap scan report for 10.10.10.3\n22/tcp open ssh OpenSSH 4.7p1\n80/tcp open http Apache 2.2\n";

    #[test]
    fn add_by_hand_makes_the_note_a_scan_would() {
        let (_d, v) = setup("10.10.10.3");
        // Cleaned like scan input: case, spaces and odd characters.
        let s = add(&v, "Lame", 8080, "TCP", " HTTP Proxy ").unwrap();
        assert_eq!((s.path.as_str(), s.port, s.proto.as_str(), s.service.as_str()), ("boxes/Lame/services/8080-http-proxy.md", 8080, "tcp", "http-proxy"));
        let doc = v.read_note(&s.path).unwrap();
        assert!(doc.contains("type: service") && doc.contains("# 8080/tcp · http-proxy"), "{doc}");
        assert_eq!(list(&v, "Lame").len(), 1);
        let tl = v.read_note("boxes/Lame/timeline.md").unwrap();
        assert!(tl.contains("· service

Added service `8080/tcp` http-proxy by hand."), "{tl}");

        // UDP gets its own note; the same port/protocol is refused, not overwritten.
        assert_eq!(add(&v, "Lame", 161, "udp", "snmp").unwrap().path, "boxes/Lame/services/161-udp-snmp.md");
        assert!(matches!(add(&v, "Lame", 8080, "tcp", "other"), Err(AppError::Exists(_))));
        assert!(v.read_note(&s.path).unwrap().contains("http-proxy"));
        // A later scan of that port updates the hand-made note as usual.
        let r = import(&v, "Lame", "Nmap scan report for 10.10.10.3
8080/tcp open http-proxy Squid 4.10
", "test").unwrap();
        assert_eq!((r.created, r.updated), (0, 1));
    }

    #[test]
    fn add_by_hand_refuses_bad_input() {
        let (_d, v) = setup("10.10.10.3");
        assert!(add(&v, "Lame", 0, "tcp", "http").is_err(), "port 0");
        assert!(add(&v, "Lame", 80, "icmp", "http").is_err(), "protocol");
        assert!(add(&v, "Lame", 80, "tcp", "   ").is_err(), "empty name");
        assert!(add(&v, "Nope", 80, "tcp", "http").is_err(), "no such box");
        assert!(add(&v, "../x", 80, "tcp", "http").is_err(), "bad box name");
        // Path characters can't escape the services folder.
        let s = add(&v, "Lame", 81, "tcp", "../../etc").unwrap();
        assert_eq!(s.path, "boxes/Lame/services/81-etc.md");
        assert!(list(&v, "Lame").iter().all(|s| s.path.starts_with("boxes/Lame/services/")));
    }

    #[test]
    fn import_creates_then_updates() {
        let (_d, v) = setup("10.10.10.3");
        let r = import(&v, "Lame", SCAN, "pasted output").unwrap();
        assert_eq!((r.created, r.updated), (2, 0));
        let svcs = list(&v, "Lame");
        assert_eq!(svcs.iter().map(|s| s.path.as_str()).collect::<Vec<_>>(), ["boxes/Lame/services/22-ssh.md", "boxes/Lame/services/80-http.md"]);

        // User notes and step progress survive a re-import with new banners.
        let p = "boxes/Lame/services/80-http.md";
        let doc = v.read_note(p).unwrap().replacen("---\n\n", "steps:\n  web_x: done\n---\n\n", 1) + "found a login page\n";
        v.write_note(p, &doc).unwrap();
        let r = import(&v, "Lame", "Nmap scan report for 10.10.10.3\n80/tcp open http Apache 2.4.41\n", "inbox").unwrap();
        assert_eq!((r.created, r.updated), (0, 1));
        let doc = v.read_note(p).unwrap();
        assert!(doc.contains("product: \"Apache 2.4.41\""), "{doc}");
        assert!(doc.contains("web_x: done"));
        assert!(doc.ends_with("found a login page\n"));

        let tl = v.read_note("boxes/Lame/timeline.md").unwrap();
        assert!(tl.contains("Imported nmap scan from pasted output: `22/tcp` ssh, `80/tcp` http. 2 new, 0 updated."));
        assert!(!v.list_md("boxes/Lame/scans").is_empty());
    }

    #[test]
    fn wrong_host_is_refused_and_missing_ip_is_filled() {
        let (_d, v) = setup("10.10.10.9");
        assert!(import(&v, "Lame", SCAN, "paste").unwrap_err().to_string().contains("10.10.10.3"));

        let (_d2, v2) = setup("");
        import(&v2, "Lame", SCAN, "paste").unwrap();
        assert_eq!(boxes::get(&v2, "Lame").unwrap().meta.ip.as_deref(), Some("10.10.10.3"));
    }
}
