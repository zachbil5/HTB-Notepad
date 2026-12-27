//! Service notes (`services/<port>-<service>.md`): reading them back and
//! writing them. Where a service comes from (a scan, or added by hand) is in
//! the top-level `services.rs`.

use serde::Serialize;

use crate::error::{AppError, Result};
use crate::frontmatter::{self, Frontmatter, Value};
use crate::scan::{self, Service};
use crate::vault::Vault;

use super::model::services_dir;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceSummary {
    pub path: String,
    pub port: u16,
    pub proto: String,
    pub service: String,
    pub banner: String,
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

/// A box's services, sorted by port.
pub fn list(vault: &Vault, box_name: &str) -> Vec<ServiceSummary> {
    let mut out: Vec<ServiceSummary> = vault.list_md(&services_dir(box_name)).iter().filter_map(|p| read(vault, p)).collect();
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
pub fn upsert(vault: &Vault, box_name: &str, existing: &[ServiceSummary], s: &Service) -> Result<bool> {
    if let Some(found) = existing.iter().find(|e| e.port == s.port && e.proto == s.proto) {
        let doc = vault.read_note(&found.path)?;
        let (fm, body) = frontmatter::split(&doc).map_err(AppError::Rejected)?;
        let mut fm = fm.unwrap_or_default();
        write_fields(&mut fm, s);
        vault.write_note(&found.path, &format!("{}{}", frontmatter::serialize(&fm), body))?;
        return Ok(false);
    }
    create(vault, box_name, s)?;
    Ok(true)
}

/// A new service note: the scan fields, a heading and an empty Notes
/// section, creating `services/` if needed. Returns its path.
pub fn create(vault: &Vault, box_name: &str, s: &Service) -> Result<String> {
    let mut fm = Frontmatter::default();
    write_fields(&mut fm, s);
    let banner = s.banner();
    let banner = if banner.is_empty() { "_No version detected._".to_string() } else { format!("`{banner}`") };
    let doc = format!("{}\n# {}/{} · {}\n\n{banner}\n\n## Notes\n\n", frontmatter::serialize(&fm), s.port, s.proto, s.service);
    let dir = services_dir(box_name);
    let mut path = format!("{dir}/{}-{}.md", s.port, s.service);
    if s.proto != "tcp" {
        path = format!("{dir}/{}-{}-{}.md", s.port, s.proto, s.service);
    }
    ensure_services_dir(vault, box_name)?;
    vault.create_file(&path, &doc)?;
    Ok(path)
}

fn ensure_services_dir(vault: &Vault, box_name: &str) -> Result<()> {
    if !vault.dir_exists(&services_dir(box_name)) {
        vault.create_folder(&format!("boxes/{box_name}"), "services")?;
    }
    Ok(())
}
