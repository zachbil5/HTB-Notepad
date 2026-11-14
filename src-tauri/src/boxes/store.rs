//! Creating, reading, updating and deleting box workspaces on disk.

use crate::clock::{self, now_iso};
use crate::error::{AppError, Result};
use crate::frontmatter::{self, Frontmatter};
use crate::starter;
use crate::text::capitalize;
use crate::validate;
use crate::vault::Vault;

use super::hosts::hosts_cmd;
use super::meta::{check_hosts, check_vars, from_frontmatter, optional, to_frontmatter};
use super::model::{paths, BoxMeta, BoxPatch, BoxView, NewBox, Phase, BOXES_DIR};
use super::retro::ensure_retro;
use super::timeline::{append, entry};

const TEMPLATE_PATH: &str = "templates/new-box.md";

fn view(vault: &Vault, meta: BoxMeta) -> BoxView {
    let p = paths(&meta.name);
    let services = crate::services::list(vault, &meta.name);
    let retro = vault.file_exists(&p.retro).then_some(p.retro);
    let hosts_cmd = hosts_cmd(vault, &meta);
    BoxView { meta, notes: p.notes, timeline: p.timeline, loot: p.loot, services, retro, hosts_cmd }
}

/// Names of every box in the vault (folders under boxes/ with a box.md).
pub fn list_names(vault: &Vault) -> Vec<String> {
    let mut names: Vec<String> = vault
        .md_files()
        .into_iter()
        .filter_map(|(path, _, _)| {
            let mut parts = path.split('/');
            match (parts.next(), parts.next(), parts.next(), parts.next()) {
                (Some(BOXES_DIR), Some(name), Some("box.md"), None) => Some(name.to_string()),
                _ => None,
            }
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

fn render(template: &str, m: &BoxMeta) -> String {
    template
        .replace("{{NAME}}", &m.name)
        .replace("{{IP}}", m.ip.as_deref().unwrap_or(""))
        .replace("{{DOMAIN}}", m.domain.as_deref().unwrap_or(""))
        .replace("{{OS}}", &capitalize(m.os.as_str()))
        .replace("{{DIFFICULTY}}", &capitalize(m.difficulty.as_str()))
        .replace("{{DATE}}", &clock::today())
}

fn read_box(vault: &Vault, name: &str) -> Result<(String, Frontmatter, String)> {
    let name = validate::box_name(name)?;
    let doc = vault.read_note(&paths(&name).notes)?;
    let (fm, body) = frontmatter::split(&doc).map_err(|e| AppError::Rejected(format!("box.md: {e}")))?;
    let fm = fm.ok_or_else(|| AppError::Rejected("box.md has no frontmatter block".into()))?;
    let body = body.to_string();
    Ok((name, fm, body))
}

pub fn create(vault: &Vault, input: NewBox) -> Result<BoxView> {
    let name = validate::box_name(&input.name)?;
    let meta = BoxMeta {
        name: name.clone(),
        ip: optional(&input.ip, validate::ip)?,
        domain: optional(&input.domain, validate::hostname)?,
        hosts: check_hosts(&input.hosts)?,
        os: input.os,
        difficulty: input.difficulty,
        phase: Phase::Recon,
        profile: input.profile,
        user_owned: None,
        root_owned: None,
        retired: false,
        created: Some(now_iso()),
        vars: check_vars(&input.vars)?,
    };
    if !vault.dir_exists(BOXES_DIR) {
        vault.create_folder("", BOXES_DIR)?;
    }
    vault.create_folder(BOXES_DIR, &name).map_err(|e| match e {
        AppError::Exists(_) => AppError::Exists(format!("a box named {name}")),
        e => e,
    })?;
    let p = paths(&name);
    vault.create_folder(&p.dir, "services")?;
    vault.create_folder(&p.dir, "scans")?;

    let template = vault.read_note(TEMPLATE_PATH).unwrap_or_else(|_| starter::NEW_BOX.to_string());
    let doc = format!("{}{}", frontmatter::serialize(&to_frontmatter(&meta, Frontmatter::default())), render(&template, &meta));
    vault.create_file(&p.notes, &doc)?;

    let target = meta.ip.as_deref().map(|ip| format!(" Target `{ip}`.")).unwrap_or_default();
    let created = entry(Phase::Recon, "created", &format!("Box created.{target}"));
    vault.create_file(&p.timeline, &format!("# {name} · Timeline\n\n{created}"))?;
    vault.create_file(&p.loot, &render(starter::LOOT, &meta))?;
    Ok(view(vault, meta))
}

pub fn get(vault: &Vault, name: &str) -> Result<BoxView> {
    let (name, fm, _) = read_box(vault, name)?;
    Ok(view(vault, from_frontmatter(name, &fm)?))
}

pub fn update(vault: &Vault, name: &str, patch: BoxPatch) -> Result<BoxView> {
    let (name, fm, body) = read_box(vault, name)?;
    let mut meta = from_frontmatter(name.clone(), &fm)?;
    let mut events: Vec<(&str, String)> = Vec::new();

    if let Some(ip) = &patch.ip {
        meta.ip = optional(ip, validate::ip)?;
    }
    if let Some(d) = &patch.domain {
        meta.domain = optional(d, validate::hostname)?;
    }
    if let Some(h) = &patch.hosts {
        meta.hosts = check_hosts(h)?;
    }
    if let Some(v) = &patch.vars {
        meta.vars = check_vars(v)?;
    }
    meta.os = patch.os.unwrap_or(meta.os);
    meta.difficulty = patch.difficulty.unwrap_or(meta.difficulty);
    meta.profile = patch.profile.unwrap_or(meta.profile);
    meta.retired = patch.retired.unwrap_or(meta.retired);

    if let Some(p) = patch.phase.filter(|p| *p != meta.phase) {
        meta.phase = p;
        events.push(("phase", format!("Moved to **{}**.", p.label())));
    }
    for (flag, slot, label) in [
        (patch.user_owned, &mut meta.user_owned, "User"),
        (patch.root_owned, &mut meta.root_owned, "Root"),
    ] {
        if let Some(on) = flag.filter(|on| *on != slot.is_some()) {
            *slot = on.then(now_iso);
            events.push(("milestone", if on { format!("**{label} owned.**") } else { format!("{label} flag unmarked.") }));
        }
    }

    let p = paths(&name);
    let doc = format!("{}{}", frontmatter::serialize(&to_frontmatter(&meta, fm)), body);
    vault.write_note(&p.notes, &doc)?;
    for (kind, text) in events {
        append(vault, &p.timeline, &name, &entry(meta.phase, kind, &text))?;
    }
    if meta.phase == Phase::Retro && ensure_retro(vault, &meta)? {
        let link = p.retro.trim_end_matches(".md");
        append(vault, &p.timeline, &name, &entry(meta.phase, "retro", &format!("Retrospective started: [[{link}]].")))?;
    }
    Ok(view(vault, meta))
}

/// Delete a box: its whole folder moves to the vault's `.trash/`, so it can
/// still be recovered by hand. Returns where it went. Only needs box.md to
/// exist, so a box whose frontmatter is broken can still be deleted.
pub fn delete(vault: &Vault, name: &str) -> Result<String> {
    let name = validate::box_name(name)?;
    let p = paths(&name);
    if !vault.file_exists(&p.notes) {
        return Err(AppError::NotFound(format!("box {name}")));
    }
    vault.trash_dir(&p.dir)
}
