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

/// What `nmap -oX` writes, unmodified: the header has a bare DOCTYPE.
const NMAP_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE nmaprun>
<?xml-stylesheet href="file:///usr/bin/../share/nmap/nmap.xsl" type="text/xsl"?>
<!-- Nmap 7.94SVN scan initiated Mon Jan  1 12:00:00 2024 as: nmap -sV -oX scan.xml 10.10.10.3 -->
<nmaprun scanner="nmap" args="nmap -sV -oX scan.xml 10.10.10.3" start="1704110400" version="7.94SVN" xmloutputversion="1.05">
<scaninfo type="connect" protocol="tcp" numservices="1000" services="1-1000"/>
<verbose level="0"/>
<debugging level="0"/>
<host starttime="1704110400" endtime="1704110410"><status state="up" reason="syn-ack" reason_ttl="0"/>
<address addr="10.10.10.3" addrtype="ipv4"/>
<hostnames>
<hostname name="lame.htb" type="PTR"/>
</hostnames>
<ports><port protocol="tcp" portid="22"><state state="open" reason="syn-ack" reason_ttl="0"/><service name="ssh" product="OpenSSH" version="4.7p1" method="probed" conf="10"/></port>
</ports>
</host>
<runstats><finished time="1704110410" exit="success"/><hosts up="1" down="0" total="1"/>
</runstats>
</nmaprun>
"#;

#[test]
fn unmodified_nmap_xml_is_accepted() {
    let p = parse(NMAP_XML).unwrap();
    assert_eq!(p.format, "xml");
    let h = &p.hosts[0];
    assert_eq!(h.ip.as_deref(), Some("10.10.10.3"));
    assert_eq!(h.hostnames, ["lame.htb"]);
    assert_eq!(h.services.len(), 1);
    assert_eq!((h.services[0].port, h.services[0].service.as_str()), (22, "ssh"));

    let spaced = NMAP_XML.replace("<!DOCTYPE nmaprun>", "<!DOCTYPE \t nmaprun\r\n >");
    assert!(parse(&spaced).is_ok(), "whitespace around the name is fine");
}

#[test]
fn any_other_doctype_is_refused() {
    let bare = "<!DOCTYPE nmaprun>";
    // Each file is otherwise valid, so only the DOCTYPE can be the reason.
    for doctype in [
        "<!DOCTYPE nmaprun [ <!ENTITY e \"x\"> ]>",
        "<!DOCTYPE nmaprun []>",
        "<!DOCTYPE nmaprun[]>",
        "<!DOCTYPE nmaprun SYSTEM \"http://10.10.14.1/x.dtd\">",
        "<!DOCTYPE nmaprun PUBLIC \"-//x//EN\" \"http://10.10.14.1/x.dtd\">",
        "<!DOCTYPE other>",
        "<!DOCTYPE NMAPRUN>",
        "<!DOCTYPE nmaprun2>",
        "<!DOCTYPE nmaprun\u{a0}>",
        "<!DOCTYPE nmaprun><!DOCTYPE nmaprun>",
        "<!DOCTYPE nmaprun><!DOCTYPE nmaprun [ <!ENTITY e \"x\"> ]>",
    ] {
        let err = parse(&NMAP_XML.replace(bare, doctype)).expect_err(doctype).to_string();
        assert!(err.contains("DOCTYPE"), "{doctype}: {err}");
    }

    let no_doctype = NMAP_XML.replace(bare, "");
    let inside = no_doctype.replace("<verbose level=\"0\"/>", bare);
    let after = format!("{no_doctype}{bare}");
    let after_empty_root = format!("<nmaprun/>{bare}{no_doctype}");
    for late in [inside, after, after_empty_root] {
        assert!(parse(&late).unwrap_err().to_string().contains("DOCTYPE"), "only allowed before the root");
    }
}

#[test]
fn accepted_doctype_leaves_entities_unresolved() {
    let t = NMAP_XML.replace("product=\"OpenSSH\"", "product=\"&e;\"");
    let err = parse(&t).unwrap_err().to_string();
    assert!(!err.contains("DOCTYPE"), "the entity must be the reason: {err}");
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
