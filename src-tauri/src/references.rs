//! Built-in learning references. Playbooks refer to these by id; the app only
//! ever opens URLs from this list, never one taken from a note.

pub struct Reference {
    pub id: &'static str,
    pub title: &'static str,
    pub url: &'static str,
    /// Walkthroughs: only offered on boxes marked retired (HTB rules).
    pub retired_only: bool,
}

pub const REFERENCES: &[Reference] = &[
    Reference { id: "htb-academy", title: "HTB Academy", url: "https://academy.hackthebox.com/", retired_only: false },
    Reference { id: "nmap-book", title: "Nmap Reference Guide", url: "https://nmap.org/book/man.html", retired_only: false },
    Reference { id: "hacktricks", title: "HackTricks", url: "https://book.hacktricks.wiki/", retired_only: false },
    Reference {
        id: "owasp-wstg",
        title: "OWASP Web Security Testing Guide",
        url: "https://owasp.org/www-project-web-security-testing-guide/",
        retired_only: false,
    },
    Reference { id: "gtfobins", title: "GTFOBins", url: "https://gtfobins.github.io/", retired_only: false },
    Reference { id: "lolbas", title: "LOLBAS", url: "https://lolbas-project.github.io/", retired_only: false },
    Reference { id: "seclists", title: "SecLists (wordlists)", url: "https://github.com/danielmiessler/SecLists", retired_only: false },
    Reference { id: "cve", title: "CVE search", url: "https://www.cve.org/", retired_only: false },
    Reference { id: "nvd", title: "NIST NVD", url: "https://nvd.nist.gov/vuln/search", retired_only: false },
    Reference { id: "0xdf", title: "0xdf writeups", url: "https://0xdf.gitlab.io/", retired_only: true },
    Reference { id: "ippsec", title: "IppSec (search)", url: "https://ippsec.rocks/", retired_only: true },
];

pub fn find(id: &str) -> Option<&'static Reference> {
    REFERENCES.iter().find(|r| r.id == id)
}
