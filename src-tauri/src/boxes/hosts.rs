//! The `/etc/hosts` command offered in the box header, rendered from the
//! profile's HOSTS_CMD (docs/features.md#environment-profiles).

use std::collections::BTreeMap;

use crate::template::{self, Var};
use crate::vault::Vault;

use super::model::BoxMeta;
use super::profile::profile_vars;

/// Used when the box's profile doesn't set HOSTS_CMD.
const DEFAULT_HOSTS_CMD: &str = "echo '{{IP}} {{HOSTS}}' | sudo tee -a /etc/hosts";

/// The domain followed by any extra hosts (all validated hostnames).
pub fn host_names(m: &BoxMeta) -> Vec<String> {
    m.domain.iter().chain(m.hosts.iter()).cloned().collect()
}

/// `/etc/hosts` command from the profile's HOSTS_CMD (or the default). IP and
/// hostnames are validated, so they go in unquoted; nothing is returned if
/// either is missing or the template uses a variable we can't fill.
pub(super) fn hosts_cmd(vault: &Vault, m: &BoxMeta) -> Option<String> {
    let names = host_names(m);
    let ip = m.ip.clone()?;
    if names.is_empty() {
        return None;
    }
    let template = profile_vars(vault, m.profile)
        .remove("HOSTS_CMD")
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_HOSTS_CMD.to_string());
    let mut vars = BTreeMap::new();
    vars.insert("IP".to_string(), Var { value: ip, trusted: true });
    vars.insert("HOSTS".to_string(), Var { value: names.join(" "), trusted: true });
    let r = template::render(&template, &vars);
    r.missing.is_empty().then_some(r.text)
}
