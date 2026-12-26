//! The built-in ports & services deck (docs/features.md#recall-drills): a port on the front;
//! the service, a first move and the security control it maps to on the
//! back. First moves are nudges, never commands (the same content rule as
//! starter hints, checked by a test). Controls are NIST SP 800-53 Rev. 5.
//! Not here: scheduling (schedule.rs).

pub struct PortCard {
    pub port: u16,
    pub proto: &'static str,
    /// nmap's service name, then what it is.
    pub service: &'static str,
    pub what: &'static str,
    pub first_move: &'static str,
    /// (control id, control name)
    pub control: (&'static str, &'static str),
    /// Why that control is the one a finding here points at.
    pub why: &'static str,
}

const AC3: (&str, &str) = ("AC-3", "Access Enforcement");
const AC6: (&str, &str) = ("AC-6", "Least Privilege");
const AC14: (&str, &str) = ("AC-14", "Permitted Actions Without Identification or Authentication");
const AC17: (&str, &str) = ("AC-17", "Remote Access");
const CM6: (&str, &str) = ("CM-6", "Configuration Settings");
const CM7: (&str, &str) = ("CM-7", "Least Functionality");
const IA2: (&str, &str) = ("IA-2", "Identification and Authentication (Organizational Users)");
const IA5: (&str, &str) = ("IA-5", "Authenticator Management");
const SC8: (&str, &str) = ("SC-8", "Transmission Confidentiality and Integrity");
const SI10: (&str, &str) = ("SI-10", "Information Input Validation");

const fn c(
    port: u16,
    proto: &'static str,
    service: &'static str,
    what: &'static str,
    first_move: &'static str,
    control: (&'static str, &'static str),
    why: &'static str,
) -> PortCard {
    PortCard { port, proto, service, what, first_move, control, why }
}

pub const PORTS: &[PortCard] = &[
    c(
        21,
        "tcp",
        "ftp",
        "File Transfer Protocol",
        "Check whether anonymous login works, then what you can read and whether you can upload.",
        AC14,
        "Anonymous access is an action allowed without identifying the user.",
    ),
    c(
        22,
        "tcp",
        "ssh",
        "Secure Shell",
        "Note the version, then try credentials you found elsewhere. Guessing passwords is a last resort.",
        IA5,
        "Reused or weak passwords are an authenticator management failure.",
    ),
    c(
        23,
        "tcp",
        "telnet",
        "Telnet remote login",
        "Try default credentials, and remember everything sent to it crosses the network in the clear.",
        SC8,
        "Cleartext logins break transmission confidentiality.",
    ),
    c(
        25,
        "tcp",
        "smtp",
        "Mail transfer",
        "Check whether it confirms which users exist, or relays mail for anyone.",
        CM7,
        "User lookup and open relay are features that should be turned off.",
    ),
    c(
        53,
        "tcp",
        "domain",
        "DNS",
        "Ask for a zone transfer of the box's domain to learn its other hostnames.",
        AC3,
        "Zone transfers should only be allowed to the DNS servers that need them.",
    ),
    c(
        69,
        "udp",
        "tftp",
        "Trivial FTP",
        "There's no login at all: try fetching files whose names you can guess, such as configs.",
        AC14,
        "Every TFTP request is an action without identification.",
    ),
    c(
        80,
        "tcp",
        "http",
        "Web server",
        "Use the site like a visitor first, then find out what it's built with and look for paths it doesn't link to.",
        SI10,
        "Most web findings come down to input the application trusts.",
    ),
    c(
        88,
        "tcp",
        "kerberos-sec",
        "Kerberos, usually a domain controller",
        "Find valid usernames, then look for accounts that don't require pre-authentication.",
        IA5,
        "Roastable accounts are only a risk because their passwords can be cracked offline.",
    ),
    c(
        110,
        "tcp",
        "pop3",
        "Mail retrieval (POP3)",
        "Once you have credentials, read the mailbox: mail often holds more credentials.",
        SC8,
        "Plain POP3 sends the password and the mail in the clear.",
    ),
    c(
        111,
        "tcp",
        "rpcbind",
        "RPC port mapper",
        "List the RPC services it advertises; NFS often turns up here.",
        CM7,
        "Each advertised RPC service is functionality that may not be needed.",
    ),
    c(
        135,
        "tcp",
        "msrpc",
        "Windows RPC",
        "Enumerate the endpoints; with any valid account it can list users and groups.",
        AC3,
        "What an authenticated user may query here is an access enforcement question.",
    ),
    c(
        139,
        "tcp",
        "netbios-ssn",
        "NetBIOS session service (SMB)",
        "Same approach as 445 on older systems: try a null session and list the shares.",
        AC14,
        "Null sessions are actions allowed without identification.",
    ),
    c(
        143,
        "tcp",
        "imap",
        "Mail retrieval (IMAP)",
        "With credentials, look through every folder, not just the inbox.",
        SC8,
        "Plain IMAP sends the password and the mail in the clear.",
    ),
    c(
        161,
        "udp",
        "snmp",
        "SNMP",
        "Try common community strings; a readable tree can list users, processes and installed software.",
        IA5,
        "Default community strings are default authenticators that were never changed.",
    ),
    c(
        389,
        "tcp",
        "ldap",
        "LDAP directory",
        "Check whether an anonymous bind works and what the directory says about users.",
        AC14,
        "Anonymous binds allow reading the directory without identification.",
    ),
    c(
        443,
        "tcp",
        "https",
        "Web server over TLS",
        "Read the certificate for hostnames, then treat it like any web server.",
        SI10,
        "As with HTTP, most findings come from input the application trusts.",
    ),
    c(
        445,
        "tcp",
        "microsoft-ds",
        "SMB file sharing",
        "Try a null or guest session, list the shares and check which ones you can read or write.",
        AC3,
        "Share permissions are access enforcement.",
    ),
    c(
        873,
        "tcp",
        "rsync",
        "rsync file sync",
        "List the modules; some can be read or written without a password.",
        AC14,
        "Open modules allow file access without identification.",
    ),
    c(
        1433,
        "tcp",
        "ms-sql-s",
        "Microsoft SQL Server",
        "Try reused or default credentials; with access, see what the database account is allowed to run.",
        AC6,
        "A database login that can run system commands has far more privilege than it needs.",
    ),
    c(
        2049,
        "tcp",
        "nfs",
        "Network File System",
        "List the exports and who may mount them, then look at file ownership on what you can mount.",
        AC3,
        "Export rules and file ownership decide who can read and write.",
    ),
    c(
        3306,
        "tcp",
        "mysql",
        "MySQL or MariaDB",
        "Try reused or default credentials, then look for credentials stored in its tables.",
        IA5,
        "Default and reused database passwords are authenticator management failures.",
    ),
    c(
        3389,
        "tcp",
        "ms-wbt-server",
        "Remote Desktop",
        "Note the hostname it reveals, and try credentials you found elsewhere.",
        AC17,
        "Remote desktop is remote access that should be limited and monitored.",
    ),
    c(
        3632,
        "tcp",
        "distccd",
        "distcc compile daemon",
        "It runs build jobs for whoever connects: check its version for known issues.",
        CM7,
        "A compile service open to the network is functionality that shouldn't be there.",
    ),
    c(
        5432,
        "tcp",
        "postgresql",
        "PostgreSQL",
        "Try reused or default credentials; with access, check what the role is allowed to do.",
        AC6,
        "Superuser roles for applications give far more than they need.",
    ),
    c(
        5900,
        "tcp",
        "vnc",
        "VNC remote desktop",
        "Check whether it asks for a password at all.",
        IA2,
        "A desktop with no password has no identification and authentication.",
    ),
    c(
        5985,
        "tcp",
        "wsman",
        "Windows Remote Management",
        "With a user's password or hash, this can be your shell.",
        AC17,
        "WinRM is remote access, and who may use it should be limited.",
    ),
    c(
        6379,
        "tcp",
        "redis",
        "Redis key-value store",
        "Check whether it answers without authentication, and what it lets you write.",
        CM6,
        "Running with no password and full access is a configuration setting left at its default.",
    ),
    c(
        8080,
        "tcp",
        "http-proxy",
        "Second web server or proxy",
        "Often an admin panel or app server such as Tomcat: look for default credentials.",
        IA5,
        "Admin panels with default passwords are an authenticator management failure.",
    ),
    c(
        11211,
        "tcp",
        "memcache",
        "Memcached",
        "It has no authentication by default: see what keys it holds.",
        CM7,
        "A cache reachable from the network is more than the application needs.",
    ),
    c(
        27017,
        "tcp",
        "mongodb",
        "MongoDB",
        "Check whether it allows access without authentication, then list its databases.",
        CM6,
        "Authentication off is a configuration setting left at an insecure default.",
    ),
];

/// "port-445-tcp"
pub fn card_id(p: &PortCard) -> String {
    format!("port-{}-{}", p.port, p.proto)
}
