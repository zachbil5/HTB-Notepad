//! nmap output parsing (XML, normal and grepable formats).
//!
//! Scan content is attacker-influenced (banners, hostnames, HTTP titles), so
//! every field is validated or sanitized here before it reaches the vault
//! (DESIGN §6.3). XML with a DOCTYPE is refused outright: no DTDs, no
//! entities, no external resolution.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use serde::Serialize;

use crate::boxes::sanitize;
use crate::error::{AppError, Result};
use crate::validate;
use crate::vault::is_deceptive;

pub const MAX_SCAN_BYTES: usize = 20 * 1024 * 1024;
const MAX_XML_DEPTH: usize = 64;
const MAX_XML_EVENTS: usize = 2_000_000;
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
fn clean(s: &str, max: usize) -> String {
    let s = sanitize(s);
    let s: String = s.chars().filter(|c| !is_deceptive(*c) && *c != '`').collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    s.chars().take(max).collect()
}

/// nmap service names: lowercase [a-z0-9_-], "ssl/http" and tunnel=ssl → "https".
fn service_name(name: &str, tunnel: &str) -> String {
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

fn proto(p: &str) -> Option<String> {
    let p = p.trim().to_ascii_lowercase();
    matches!(p.as_str(), "tcp" | "udp" | "sctp").then_some(p)
}

fn add_hostname(host: &mut Host, name: &str) {
    if let Ok(h) = validate::hostname(name) {
        if !host.hostnames.contains(&h) && host.hostnames.len() < 16 {
            host.hostnames.push(h);
        }
    }
}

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

/// Merge entries for the same host (e.g. several scans pasted together) and
/// drop duplicate ports, keeping the most detailed banner.
fn merge(hosts: Vec<Host>) -> Vec<Host> {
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

fn xml_err(e: impl std::fmt::Display) -> AppError {
    AppError::Rejected(format!("invalid nmap XML: {e}"))
}

fn attr(e: &BytesStart, key: &str) -> Result<String> {
    for a in e.attributes() {
        let a = a.map_err(xml_err)?;
        if a.key.as_ref() == key {
            return Ok(a.normalized_value(XmlVersion::Implicit1_0).map_err(xml_err)?.into_owned());
        }
    }
    Ok(String::new())
}

#[derive(Default)]
struct XmlState {
    hosts: Vec<Host>,
    host: Option<Host>,
    port: Option<(Service, bool)>,
}

impl XmlState {
    fn element(&mut self, e: &BytesStart, empty: bool) -> Result<()> {
        match e.name().as_ref() {
            "host" => {
                self.host = Some(Host::default());
                if empty {
                    self.end_host();
                }
            }
            "address" => {
                let kind = attr(e, "addrtype")?;
                if let (Some(h), "ipv4" | "ipv6") = (self.host.as_mut(), kind.as_str()) {
                    if h.ip.is_none() {
                        h.ip = validate::ip(&attr(e, "addr")?).ok();
                    }
                }
            }
            "hostname" => {
                let name = attr(e, "name")?;
                if let Some(h) = self.host.as_mut() {
                    add_hostname(h, &name);
                }
            }
            "port" => {
                let port = attr(e, "portid")?.parse::<u16>().ok();
                let proto = proto(&attr(e, "protocol")?);
                self.port = match (port, proto) {
                    (Some(port), Some(proto)) => Some((
                        Service {
                            port,
                            proto,
                            service: "unknown".into(),
                            product: String::new(),
                            version: String::new(),
                            extra: String::new(),
                        },
                        false,
                    )),
                    _ => None,
                };
                if empty {
                    self.end_port();
                }
            }
            "state" => {
                if let Some((_, open)) = self.port.as_mut() {
                    *open = attr(e, "state")? == "open";
                }
            }
            "service" => {
                if let Some((s, _)) = self.port.as_mut() {
                    s.service = service_name(&attr(e, "name")?, &attr(e, "tunnel")?);
                    s.product = clean(&attr(e, "product")?, 120);
                    s.version = clean(&attr(e, "version")?, 80);
                    s.extra = clean(&attr(e, "extrainfo")?, 120);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn end_port(&mut self) {
        if let (Some((s, true)), Some(h)) = (self.port.take(), self.host.as_mut()) {
            h.services.push(s);
        }
    }

    fn end_host(&mut self) {
        if let Some(h) = self.host.take() {
            self.hosts.push(h);
        }
    }
}

fn parse_xml(text: &str) -> Result<Vec<Host>> {
    let mut reader = Reader::from_str(text);
    let mut st = XmlState::default();
    let mut depth = 0usize;
    let mut events = 0usize;
    loop {
        events += 1;
        if events > MAX_XML_EVENTS {
            return Err(AppError::Rejected("nmap XML has too many elements".into()));
        }
        match reader.read_event().map_err(xml_err)? {
            Event::DocType(_) => {
                return Err(AppError::Rejected("XML with a DOCTYPE is refused (no DTDs or entities)".into()))
            }
            Event::Start(e) => {
                depth += 1;
                if depth > MAX_XML_DEPTH {
                    return Err(AppError::Rejected("nmap XML is nested too deeply".into()));
                }
                st.element(&e, false)?;
            }
            Event::Empty(e) => st.element(&e, true)?,
            Event::End(e) => {
                depth = depth.saturating_sub(1);
                match e.name().as_ref() {
                    "port" => st.end_port(),
                    "host" => st.end_host(),
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(st.hosts)
}

/// The text after the first `n` whitespace-separated tokens.
fn after_tokens(line: &str, n: usize) -> &str {
    let mut s = line.trim_start();
    for _ in 0..n {
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        s = s[end..].trim_start();
    }
    s
}

/// `22/tcp open ssh OpenSSH 7.6p1 Ubuntu 4ubuntu0.3 (Ubuntu Linux; protocol 2.0)`
fn parse_port_line(line: &str) -> Option<Service> {
    let mut it = line.split_whitespace();
    let (port, p) = it.next()?.split_once('/')?;
    let port = port.parse::<u16>().ok()?;
    let proto = proto(p)?;
    if it.next()? != "open" {
        return None;
    }
    let service = service_name(it.next().unwrap_or("unknown"), "");
    Some(Service { port, proto, service, product: clean(after_tokens(line, 3), 200), version: String::new(), extra: String::new() })
}

fn parse_normal(text: &str) -> Vec<Host> {
    let mut hosts = Vec::new();
    let mut cur: Option<Host> = None;
    for line in text.lines() {
        let line = line.trim_end();
        if let Some(rest) = line.strip_prefix("Nmap scan report for ") {
            hosts.extend(cur.take());
            let mut h = Host::default();
            match rest.rsplit_once(" (") {
                Some((name, ip)) => {
                    h.ip = validate::ip(ip.trim_end_matches(')')).ok();
                    add_hostname(&mut h, name);
                }
                None => {
                    h.ip = validate::ip(rest).ok();
                    if h.ip.is_none() {
                        add_hostname(&mut h, rest);
                    }
                }
            }
            cur = Some(h);
        } else if let Some(s) = parse_port_line(line) {
            cur.get_or_insert_with(Host::default).services.push(s);
        }
    }
    hosts.extend(cur);
    hosts
}

/// `Host: 10.10.10.3 (lame.htb)\tPorts: 22/open/tcp//ssh//OpenSSH 4.7p1/, ...`
fn parse_grepable(text: &str) -> Vec<Host> {
    let mut hosts = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("Host: ") else { continue };
        let Some(ports) = line.split('\t').find_map(|f| f.trim().strip_prefix("Ports: ")) else { continue };
        let mut h = Host::default();
        let head = rest.split('\t').next().unwrap_or("");
        let mut parts = head.split_whitespace();
        h.ip = parts.next().and_then(|ip| validate::ip(ip).ok());
        if let Some(name) = parts.next().map(|n| n.trim_matches(['(', ')'])).filter(|n| !n.is_empty()) {
            add_hostname(&mut h, name);
        }
        for entry in ports.split(", ") {
            let f: Vec<&str> = entry.split('/').collect();
            if f.len() < 7 || f[1] != "open" {
                continue;
            }
            let (Ok(port), Some(proto)) = (f[0].trim().parse::<u16>(), proto(f[2])) else { continue };
            h.services.push(Service {
                port,
                proto,
                service: service_name(f[4], ""),
                // Field 7 is the version; nmap escapes '/' inside it as '|'.
                product: clean(&f[6].replace('|', "/"), 200),
                version: String::new(),
                extra: String::new(),
            });
        }
        hosts.push(h);
    }
    hosts
}

#[cfg(test)]
mod tests {
    use super::*;

    const NORMAL: &str = "Starting Nmap 7.94 ( https://nmap.org )\nNmap scan report for lame.htb (10.10.10.3)\nHost is up (0.020s latency).\nNot shown: 996 filtered tcp ports (no-response)\nPORT    STATE SERVICE     VERSION\n21/tcp  open  ftp         vsftpd 2.3.4\n22/tcp  open  ssh         OpenSSH 4.7p1 Debian 8ubuntu1 (protocol 2.0)\n|_ssh-hostkey: nope\n139/tcp open  netbios-ssn Samba smbd 3.X - 4.X (workgroup: WORKGROUP)\n443/tcp open  ssl/http?   \u{1b}[31mnginx `x`\n8080/tcp closed http-proxy\n";

    #[test]
    fn normal_output() {
        let p = parse(NORMAL).unwrap();
        assert_eq!(p.format, "normal");
        let h = &p.hosts[0];
        assert_eq!(h.ip.as_deref(), Some("10.10.10.3"));
        assert_eq!(h.hostnames, ["lame.htb"]);
        let ports: Vec<_> = h.services.iter().map(|s| (s.port, s.service.as_str())).collect();
        assert_eq!(ports, [(21, "ftp"), (22, "ssh"), (139, "netbios-ssn"), (443, "https")]);
        assert_eq!(h.services[1].banner(), "OpenSSH 4.7p1 Debian 8ubuntu1 (protocol 2.0)");
        assert_eq!(h.services[3].banner(), "nginx x", "escape codes and backticks stripped");
    }

    #[test]
    fn grepable_output() {
        let g = "# Nmap 7.94 scan\nHost: 10.10.10.3 (lame.htb)\tStatus: Up\nHost: 10.10.10.3 (lame.htb)\tPorts: 22/open/tcp//ssh//OpenSSH 4.7p1/, 445/open/tcp//netbios-ssn//Samba smbd 3.0.20-Debian/, 3632/filtered/tcp//distccd///\tIgnored State: filtered (996)\n";
        let p = parse(g).unwrap();
        assert_eq!(p.format, "grepable");
        let s = &p.hosts[0].services;
        assert_eq!(s.len(), 2);
        assert_eq!(s[1].banner(), "Samba smbd 3.0.20-Debian");
    }

    #[test]
    fn xml_output() {
        let x = r#"<?xml version="1.0"?><?xml-stylesheet href="nmap.xsl"?>
<nmaprun><host><status state="up"/><address addr="10.10.10.3" addrtype="ipv4"/><hostnames><hostname name="lame.htb" type="PTR"/></hostnames>
<ports><port protocol="tcp" portid="80"><state state="open"/><service name="http" product="Apache &amp; co" version="2.4.41" extrainfo="(Ubuntu)"/></port>
<port protocol="tcp" portid="443"><state state="open"/><service name="http" tunnel="ssl"/></port>
<port protocol="tcp" portid="25"><state state="closed"/><service name="smtp"/></port></ports></host></nmaprun>"#;
        let p = parse(x).unwrap();
        assert_eq!(p.format, "xml");
        let h = &p.hosts[0];
        assert_eq!(h.hostnames, ["lame.htb"]);
        assert_eq!(h.services.len(), 2);
        assert_eq!(h.services[0].banner(), "Apache & co 2.4.41 (Ubuntu)");
        assert_eq!(h.services[1].service, "https");
    }

    #[test]
    fn xml_attacks_refused() {
        let bomb = r#"<?xml version="1.0"?><!DOCTYPE lolz [<!ENTITY lol "lol"><!ENTITY lol2 "&lol;&lol;">]><nmaprun><host><address addr="&lol2;" addrtype="ipv4"/></host></nmaprun>"#;
        assert!(parse(bomb).unwrap_err().to_string().contains("DOCTYPE"));
        let xxe = r#"<?xml version="1.0"?><!DOCTYPE x [<!ENTITY e SYSTEM "file:///C:/Windows/win.ini">]><nmaprun>&e;</nmaprun>"#;
        assert!(parse(xxe).is_err());
        let undefined = r#"<nmaprun><host><address addr="&e;" addrtype="ipv4"/></host></nmaprun>"#;
        assert!(parse(undefined).is_err());
        let deep = format!("{}{}", "<a>".repeat(100), "</a>".repeat(100));
        assert!(parse(&deep).unwrap_err().to_string().contains("deeply"));
    }

    #[test]
    fn hostile_fields_are_neutralised() {
        let t = "Nmap scan report for x.htb;id (10.10.10.3)\n80/tcp open http/../../x Apache\u{202E} 2.4\n";
        let p = parse(t).unwrap();
        assert!(p.hosts[0].hostnames.is_empty(), "invalid hostname dropped");
        assert_eq!(p.hosts[0].services[0].service, "http-x");
        assert_eq!(p.hosts[0].services[0].banner(), "Apache 2.4");
    }

    #[test]
    fn nothing_open_is_an_error() {
        assert!(parse("hello world").is_err());
        assert!(parse("22/tcp closed ssh").is_err());
    }
}
