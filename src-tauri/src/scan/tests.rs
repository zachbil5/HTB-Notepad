//! Scan parsing tests: each format, hostile XML, and hostile field content.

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

proptest::proptest! {
    /// Hostile or garbled scan output is an error at worst, never a crash.
    #[test]
    fn parse_never_panics(text in "\\PC{0,400}") {
        let _ = parse(&text);
    }

    /// The same, biased towards things that look like nmap output.
    #[test]
    fn parse_never_panics_on_nmap_like_input(
        lines in proptest::collection::vec("(Nmap scan report for [a-z0-9.()-]{0,20}|[0-9]{1,6}/(tcp|udp|x) (open|closed) [a-z/?-]{0,12}[ -~]{0,30}|Host: [0-9.]{0,15}\tPorts: [0-9/a-z, ]{0,40}|<[a-z]{1,8}( [a-z]{1,8}=\"[^\"]{0,10}\")?/?>)", 0..12)
    ) {
        let _ = parse(&lines.join("\n"));
    }
}
