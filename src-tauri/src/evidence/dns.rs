//! Hostnames from DNS records in tool output: dig answers and AXFR zone
//! transfers (docs/features.md#tool-output-as-evidence). Pure. Every name it returns has passed
//! `validate::hostname` and is in that function's canonical form; whether any
//! of them is added to the box is the user's choice, checked in `store.rs`.

use serde::Serialize;

use crate::validate;

/// More than a box can hold (32 hosts); the rest are dropped.
const MAX_SUGGESTED: usize = 64;
/// Longer lines aren't DNS answers; skipping them keeps the work linear.
const MAX_LINE: usize = 2048;
/// Fields read from one line: enough for any record we take names from.
const MAX_FIELDS: usize = 12;

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostSuggestions {
    /// The zone from its SOA record, offered only when the box has no domain.
    pub domain: Option<String>,
    /// Names under the domain (all names when there's none), new to the box.
    pub hosts: Vec<String>,
}

/// One answer line, `name [ttl] IN [ttl] TYPE data…`: the record type and
/// the raw names in it (owner first, then the target the type points at).
/// Lines without the `IN` class (comments, other tools' output) aren't records.
fn record(line: &str) -> Option<(String, Vec<&str>)> {
    if line.len() > MAX_LINE || line.starts_with(';') {
        return None;
    }
    let f: Vec<&str> = line.split_whitespace().take(MAX_FIELDS).collect();
    let digits = |s: &&str| s.bytes().all(|b| b.is_ascii_digit());
    let mut i = 1;
    if f.get(i).is_some_and(digits) {
        i += 1;
    }
    if !f.get(i)?.eq_ignore_ascii_case("IN") {
        return None;
    }
    i += 1;
    if f.get(i).is_some_and(digits) {
        i += 1;
    }
    let rtype = f.get(i)?.to_ascii_uppercase();
    let data = &f[i + 1..];
    let target = match rtype.as_str() {
        "A" | "AAAA" | "TXT" | "HINFO" | "CAA" => None,
        "CNAME" | "NS" | "PTR" | "DNAME" | "SOA" => data.first(),
        "MX" => data.get(1),
        "SRV" => data.get(3),
        _ => return None,
    };
    Some((rtype, std::iter::once(f[0]).chain(target.copied()).collect()))
}

/// A record name as a host the box could use, or `None`: wildcards, service
/// labels (`_ldap._tcp`) and reverse-lookup (`.arpa`) names never are.
fn host(raw: &str) -> Option<String> {
    if raw.contains('*') || raw.split('.').any(|l| l.starts_with('_')) {
        return None;
    }
    let h = validate::hostname(raw).ok()?;
    (h != "arpa" && !h.ends_with(".arpa")).then_some(h)
}

/// Suggested hosts (and domain) from `text`. `box_domain` narrows the names
/// to that zone; `known` are the box's hosts already, which aren't offered
/// again.
pub fn suggest(text: &str, box_domain: Option<&str>, known: &[String]) -> HostSuggestions {
    let mut soa: Option<String> = None;
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some((rtype, raw)) = record(line.trim()) else { continue };
        for (i, name) in raw.iter().enumerate() {
            let Some(h) = host(name) else { continue };
            if rtype == "SOA" && i == 0 && soa.is_none() {
                soa = Some(h.clone());
            }
            names.push(h);
        }
    }
    let box_domain = box_domain.and_then(|d| validate::hostname(d).ok());
    let zone = box_domain.clone().or_else(|| soa.clone());
    let mut hosts: Vec<String> = Vec::new();
    for h in names {
        let fits = zone.as_deref().is_none_or(|z| h.len() > z.len() + 1 && h.ends_with(&format!(".{z}")));
        if fits && !known.contains(&h) && !hosts.contains(&h) && hosts.len() < MAX_SUGGESTED {
            hosts.push(h);
        }
    }
    HostSuggestions { domain: if box_domain.is_none() { soa } else { None }, hosts }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AXFR: &str = "\
; <<>> DiG 9.18.24 <<>> axfr @10.10.11.1 cozy.htb
;; global options: +cmd
cozy.htb.\t\t604800\tIN\tSOA\tns1.cozy.htb. admin.cozy.htb. 2 604800 86400 2419200 604800
cozy.htb.\t\t604800\tIN\tNS\tns1.cozy.htb.
cozy.htb.\t\t604800\tIN\tMX\t10 mail.cozy.htb.
admin.cozy.htb.\t\t604800\tIN\tA\t10.10.11.1
dev.cozy.htb.\t\t604800\tIN\tCNAME\twww.cozy.htb.
*.cozy.htb.\t\t604800\tIN\tA\t10.10.11.1
_ldap._tcp.cozy.htb.\t604800\tIN\tSRV\t0 100 389 dc01.cozy.htb.
evil.cozy.htb;id.\t604800\tIN\tA\t10.10.11.1
1.11.10.10.in-addr.arpa. 604800 IN PTR ns1.cozy.htb.
cozy.htb.\t\t604800\tIN\tSOA\tns1.cozy.htb. admin.cozy.htb. 2 604800 86400 2419200 604800
;; XFR size: 9 records (messages 1, bytes 300)
";

    #[test]
    fn reads_a_zone_transfer() {
        let s = suggest(AXFR, None, &[]);
        assert_eq!(s.domain.as_deref(), Some("cozy.htb"));
        // SOA's rname (admin.cozy.htb, an email) is skipped as data but the
        // A record names it too. Wildcards, _srv owners, `;id` and .arpa are not offered.
        assert_eq!(s.hosts, ["ns1.cozy.htb", "mail.cozy.htb", "admin.cozy.htb", "dev.cozy.htb", "www.cozy.htb", "dc01.cozy.htb"]);
    }

    #[test]
    fn narrows_to_the_box_domain_and_skips_known_hosts() {
        let s = suggest(AXFR, Some("cozy.htb"), &["dev.cozy.htb".into()]);
        assert_eq!(s.domain, None, "the box already has a domain");
        assert!(!s.hosts.contains(&"dev.cozy.htb".to_string()));
        assert!(s.hosts.contains(&"www.cozy.htb".to_string()));
        let other = suggest(AXFR, Some("other.htb"), &[]);
        assert!(other.hosts.is_empty());
    }

    #[test]
    fn plain_answers_and_other_output() {
        let dig = "www.box.htb.  300  IN  A  10.10.11.2\nbox.htb. IN NS ns.box.htb.\n";
        assert_eq!(suggest(dig, None, &[]).hosts, ["www.box.htb", "box.htb", "ns.box.htb"]);
        let gobuster = "/admin (Status: 301) [Size: 312]\nFound: dev.box.htb Status: 200 [Size: 10]\n";
        assert_eq!(suggest(gobuster, None, &[]), HostSuggestions::default());
    }

    proptest::proptest! {
        /// Whatever the lines, every suggestion is a valid hostname in
        /// canonical form, under the zone when there is one, and new.
        #[test]
        fn only_valid_hostnames(
            lines in proptest::collection::vec(
                "([a-z0-9*_;.$ -]{0,12}\\.htb\\.?|[a-zA-Z0-9.;|&$` -]{0,10}) ([0-9]{1,4} )?(IN|in|CH) ([0-9]{1,3} )?(A|NS|CNAME|MX|SRV|SOA|PTR|TXT) ([0-9]{1,3} ){0,3}[a-zA-Z0-9.*_;|&$` -]{0,16}",
                0..12),
            domain in proptest::option::of("[a-z]{1,6}\\.htb"),
        ) {
            let text = lines.join("\n");
            let known = vec!["a.box.htb".to_string()];
            let s = suggest(&text, domain.as_deref(), &known);
            for h in s.hosts.iter().chain(s.domain.iter()) {
                let canonical = validate::hostname(h).ok();
                proptest::prop_assert_eq!(canonical.as_deref(), Some(h.as_str()));
            }
            let zone = domain.clone().or(s.domain.clone());
            for h in &s.hosts {
                if let Some(z) = &zone {
                    proptest::prop_assert!(h.ends_with(&format!(".{z}")), "{h} not under {z}");
                }
                proptest::prop_assert!(!known.contains(h));
            }
            proptest::prop_assert!(domain.is_none() || s.domain.is_none());
        }
    }
}
