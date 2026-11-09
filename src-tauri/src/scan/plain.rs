//! nmap's plain-text formats: normal (-oN) and grepable (-oG).

use crate::validate;

use super::model::{add_hostname, clean, proto, service_name, Host, Service};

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

pub(super) fn parse_normal(text: &str) -> Vec<Host> {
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
pub(super) fn parse_grepable(text: &str) -> Vec<Host> {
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
