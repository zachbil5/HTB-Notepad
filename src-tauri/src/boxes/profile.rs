//! The variables a profile note (`profiles/<name>.md`) supplies, for the
//! `/etc/hosts` command and playbook commands (docs/features.md#environment-profiles).

use std::collections::BTreeMap;

use crate::frontmatter::{self, Value};
use crate::validate;
use crate::vault::Vault;

use super::model::Profile;

/// The profile's `vars`, without any that fail validation. Empty when the
/// note is missing or can't be read.
pub fn profile_vars(vault: &Vault, profile: Profile) -> BTreeMap<String, String> {
    let path = format!("profiles/{}.md", profile.as_str());
    let Ok(doc) = vault.read_note(&path) else { return BTreeMap::new() };
    let Ok((Some(fm), _)) = frontmatter::split(&doc) else { return BTreeMap::new() };
    match fm.get("vars") {
        Some(Value::Map(m)) => m.iter().filter_map(|(k, v)| Some((validate::var_name(k).ok()?, validate::var_value(v).ok()?))).collect(),
        _ => BTreeMap::new(),
    }
}
