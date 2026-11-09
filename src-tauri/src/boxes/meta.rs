//! box.md frontmatter ↔ `BoxMeta`, with every field validated on the way
//! in (box.md can be edited by hand).

use std::collections::BTreeMap;

use crate::error::{AppError, Result};
use crate::frontmatter::{Frontmatter, Value};
use crate::validate;

use super::model::{BoxMeta, Difficulty, Os, Phase, Profile};

const MAX_HOSTS: usize = 32;
const MAX_VARS: usize = 64;

pub(super) fn optional(s: &str, check: fn(&str) -> Result<String>) -> Result<Option<String>> {
    let t = s.trim();
    if t.is_empty() { Ok(None) } else { check(t).map(Some) }
}

pub(super) fn check_hosts(list: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for part in list.iter().flat_map(|h| h.split([',', ' '])).filter(|p| !p.trim().is_empty()) {
        let h = validate::hostname(part)?;
        if !out.contains(&h) {
            out.push(h);
        }
    }
    if out.len() > MAX_HOSTS {
        return Err(AppError::Rejected(format!("at most {MAX_HOSTS} extra hosts")));
    }
    Ok(out)
}

pub(super) fn check_vars(vars: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>> {
    if vars.len() > MAX_VARS {
        return Err(AppError::Rejected(format!("at most {MAX_VARS} variables")));
    }
    vars.iter().map(|(k, v)| Ok((validate::var_name(k)?, validate::var_value(v)?))).collect()
}

/// A single box.md value, with box.md named in the error.
fn scalar<'a>(fm: &'a Frontmatter, key: &str) -> Result<Option<&'a str>> {
    fm.scalar(key).map_err(|e| AppError::Rejected(format!("box.md: {e}")))
}

fn truthy(s: &str) -> bool {
    !matches!(s.trim().to_ascii_lowercase().as_str(), "" | "false" | "no" | "0")
}

pub(super) fn from_frontmatter(name: String, fm: &Frontmatter) -> Result<BoxMeta> {
    let hosts = match fm.get("hosts") {
        None => Vec::new(),
        Some(Value::List(l)) => check_hosts(l)?,
        Some(Value::Scalar(s)) => check_hosts(std::slice::from_ref(s))?,
        Some(Value::Map(_)) => return Err(AppError::Rejected("box.md: `hosts` must be a list".into())),
    };
    let vars = match fm.get("vars") {
        None => BTreeMap::new(),
        Some(Value::Scalar(s)) if s.is_empty() => BTreeMap::new(),
        Some(Value::Map(m)) => check_vars(&m.iter().cloned().collect())?,
        Some(_) => return Err(AppError::Rejected("box.md: `vars` must be a map of NAME: value".into())),
    };
    let owned = |k: &str| -> Result<Option<String>> {
        Ok(scalar(fm, k)?.filter(|s| truthy(s)).map(str::to_string))
    };
    Ok(BoxMeta {
        name,
        ip: scalar(fm, "ip")?.map(validate::ip).transpose()?,
        domain: scalar(fm, "domain")?.map(validate::hostname).transpose()?,
        hosts,
        os: scalar(fm, "os")?.map(|s| Os::parse("os", s)).transpose()?.unwrap_or(Os::Other),
        difficulty: scalar(fm, "difficulty")?
            .map(|s| Difficulty::parse("difficulty", s))
            .transpose()?
            .unwrap_or(Difficulty::Unknown),
        phase: scalar(fm, "phase")?.map(|s| Phase::parse("phase", s)).transpose()?.unwrap_or(Phase::Recon),
        profile: scalar(fm, "profile")?.map(|s| Profile::parse("profile", s)).transpose()?.unwrap_or(Profile::Parrot),
        user_owned: owned("user_owned")?,
        root_owned: owned("root_owned")?,
        retired: scalar(fm, "retired")?.is_some_and(truthy),
        created: scalar(fm, "created")?.map(str::to_string),
        vars,
    })
}

/// Write known keys onto `fm`, keeping any keys the user added by hand.
pub(super) fn to_frontmatter(meta: &BoxMeta, mut fm: Frontmatter) -> Frontmatter {
    let s = |v: &str| Value::Scalar(v.to_string());
    let opt = |v: &Option<String>| Value::Scalar(v.clone().unwrap_or_default());
    fm.set("type", s("box"));
    fm.set("name", s(&meta.name));
    fm.set("ip", opt(&meta.ip));
    fm.set("domain", opt(&meta.domain));
    fm.set("hosts", Value::List(meta.hosts.clone()));
    fm.set("os", s(meta.os.as_str()));
    fm.set("difficulty", s(meta.difficulty.as_str()));
    fm.set("profile", s(meta.profile.as_str()));
    fm.set("phase", s(meta.phase.as_str()));
    fm.set("user_owned", opt(&meta.user_owned));
    fm.set("root_owned", opt(&meta.root_owned));
    fm.set("retired", s(if meta.retired { "true" } else { "false" }));
    if let Some(c) = &meta.created {
        fm.set("created", s(c));
    }
    fm.set("vars", Value::Map(meta.vars.iter().map(|(k, v)| (k.clone(), v.clone())).collect()));
    fm
}
