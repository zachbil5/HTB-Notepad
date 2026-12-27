//! Box data types: the closed choice sets (phase, OS, difficulty, profile,
//! log kind), box metadata, the API views, and where a box's files live.
//! Reading and writing them is in `meta.rs` and `store.rs`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};
use crate::vault::BOXES_DIR;

use super::services::ServiceSummary;

/// A closed set of string values, serialized as their lowercase name.
macro_rules! choice {
    ($name:ident { $($variant:ident => $s:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $(#[serde(rename = $s)] $variant),+ }

        impl $name {
            #[allow(dead_code)] // used by tests that check the frontend lists
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $s),+ }
            }
            #[allow(dead_code)] // not every choice is read from frontmatter
            pub(super) fn parse(field: &str, s: &str) -> Result<Self> {
                match s.trim().to_ascii_lowercase().as_str() {
                    $($s => Ok(Self::$variant),)+
                    other => Err(AppError::Rejected(format!("box.md: unknown {field} {other:?}"))),
                }
            }
        }
    };
}

choice!(Phase { Recon => "recon", Enum => "enum", Foothold => "foothold", Privesc => "privesc", Retro => "retro" });
choice!(Os { Linux => "linux", Windows => "windows", Other => "other" });
choice!(Difficulty { Easy => "easy", Medium => "medium", Hard => "hard", Insane => "insane", Unknown => "unknown" });
choice!(Profile { Parrot => "parrot", Kali => "kali" });
choice!(LogKind { Note => "note", Lead => "lead", DeadEnd => "dead-end", Command => "command", Output => "output" });

impl LogKind {
    /// The word written in timeline headings ("dead end" reads better than the id).
    pub(super) fn heading(self) -> &'static str {
        if self == LogKind::DeadEnd {
            "dead end"
        } else {
            self.as_str()
        }
    }
}

impl Phase {
    pub(super) fn label(self) -> &'static str {
        match self {
            Phase::Recon => "Recon",
            Phase::Enum => "Enumeration",
            Phase::Foothold => "Foothold",
            Phase::Privesc => "Privilege Escalation",
            Phase::Retro => "Retrospective",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxMeta {
    pub name: String,
    pub ip: Option<String>,
    pub domain: Option<String>,
    pub hosts: Vec<String>,
    pub os: Os,
    pub difficulty: Difficulty,
    pub phase: Phase,
    pub profile: Profile,
    pub user_owned: Option<String>,
    pub root_owned: Option<String>,
    pub retired: bool,
    pub created: Option<String>,
    pub vars: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxView {
    pub meta: BoxMeta,
    pub notes: String,
    pub timeline: String,
    pub loot: String,
    /// Service notes under services/, sorted by port.
    pub services: Vec<ServiceSummary>,
    /// boxes/<Name>/retro.md once the retrospective exists.
    pub retro: Option<String>,
    /// The profile's HOSTS_CMD rendered for this box; None without an IP and a hostname.
    pub hosts_cmd: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewBox {
    pub name: String,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub hosts: Vec<String>,
    pub os: Os,
    pub difficulty: Difficulty,
    pub profile: Profile,
    #[serde(default)]
    pub vars: BTreeMap<String, String>,
}

/// Every field is optional; an empty string clears `ip` / `domain`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxPatch {
    pub ip: Option<String>,
    pub domain: Option<String>,
    pub hosts: Option<Vec<String>>,
    pub os: Option<Os>,
    pub difficulty: Option<Difficulty>,
    pub profile: Option<Profile>,
    pub phase: Option<Phase>,
    pub user_owned: Option<bool>,
    pub root_owned: Option<bool>,
    pub retired: Option<bool>,
    pub vars: Option<BTreeMap<String, String>>,
}

/// Where a box's files live.
pub(super) struct Paths {
    pub dir: String,
    pub notes: String,
    pub timeline: String,
    pub retro: String,
    pub loot: String,
}

pub(super) fn paths(name: &str) -> Paths {
    let dir = format!("{BOXES_DIR}/{name}");
    Paths {
        notes: format!("{dir}/box.md"),
        retro: format!("{dir}/retro.md"),
        timeline: format!("{dir}/timeline.md"),
        loot: format!("{dir}/loot.md"),
        dir,
    }
}

/// A box's report findings (docs/features.md#findings).
pub fn findings_path(name: &str) -> String {
    format!("{BOXES_DIR}/{name}/findings.md")
}

/// Folder holding a box's service notes.
pub fn services_dir(name: &str) -> String {
    format!("{}/services", paths(name).dir)
}
