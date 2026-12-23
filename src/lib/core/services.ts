// Common services to pick from when adding one by hand (docs/features.md#adding-a-service-by-hand), and
// the search over them. Names are nmap's, so the playbooks that match a
// scanned service match a hand-added one too (tests/services.test.mjs
// checks every starter playbook's names are here). Suggestions only: Rust
// cleans and checks whatever is sent (services::add). Not here: anything
// box-specific.

export interface KnownService {
  /** nmap's service name, as a playbook's `services:` lists it. */
  name: string;
  port: number;
  proto: 'tcp' | 'udp';
  label: string;
}

const s = (name: string, port: number, label: string, proto: 'tcp' | 'udp' = 'tcp'): KnownService => ({ name, port, proto, label });

export const KNOWN_SERVICES: readonly KnownService[] = [
  s('ftp', 21, 'File Transfer Protocol'),
  s('ftps', 990, 'FTP over TLS'),
  s('ssh', 22, 'Secure Shell'),
  s('telnet', 23, 'Telnet remote login'),
  s('smtp', 25, 'Mail transfer (SMTP)'),
  s('submission', 587, 'Mail submission (SMTP)'),
  s('domain', 53, 'DNS'),
  s('domain', 53, 'DNS over UDP', 'udp'),
  s('tftp', 69, 'Trivial FTP', 'udp'),
  s('http', 80, 'Web server (HTTP)'),
  s('https', 443, 'Web server (HTTPS)'),
  s('http-alt', 8000, 'Web server, alternate port'),
  s('http-proxy', 8080, 'Web server or proxy on 8080'),
  s('https-alt', 8443, 'HTTPS, alternate port'),
  s('kerberos-sec', 88, 'Kerberos (Active Directory)'),
  s('pop3', 110, 'Mail retrieval (POP3)'),
  s('rpcbind', 111, 'RPC port mapper (NFS)'),
  s('msrpc', 135, 'Windows RPC'),
  s('netbios-ssn', 139, 'NetBIOS session (SMB)'),
  s('imap', 143, 'Mail retrieval (IMAP)'),
  s('snmp', 161, 'SNMP', 'udp'),
  s('ldap', 389, 'LDAP directory (Active Directory)'),
  s('microsoft-ds', 445, 'SMB file sharing'),
  s('smb', 445, 'SMB file sharing (generic name)'),
  s('kpasswd5', 464, 'Kerberos password change'),
  s('rsync', 873, 'rsync file sync'),
  s('ldapssl', 636, 'LDAP over TLS'),
  s('imaps', 993, 'IMAP over TLS'),
  s('pop3s', 995, 'POP3 over TLS'),
  s('ms-sql-s', 1433, 'Microsoft SQL Server (database)'),
  s('oracle-tns', 1521, 'Oracle database listener'),
  s('nfs', 2049, 'Network File System'),
  s('globalcatldap', 3268, 'AD global catalog'),
  s('globalcatldapssl', 3269, 'AD global catalog over TLS'),
  s('mysql', 3306, 'MySQL / MariaDB (database)'),
  s('ms-wbt-server', 3389, 'Remote Desktop (RDP)'),
  s('distccd', 3632, 'distcc compiler daemon'),
  s('postgresql', 5432, 'PostgreSQL (database)'),
  s('vnc', 5900, 'VNC remote desktop'),
  s('winrm', 5985, 'Windows Remote Management'),
  s('wsman', 5985, 'WinRM (nmap name)'),
  s('wsmans', 5986, 'WinRM over TLS'),
  s('redis', 6379, 'Redis key-value store (database)'),
  s('ajp13', 8009, 'Apache JServ (Tomcat)'),
  s('elasticsearch', 9200, 'Elasticsearch'),
  s('memcache', 11211, 'Memcached'),
  s('mongodb', 27017, 'MongoDB (database)'),
];

/** Matches on name, label or port; the closest matches first. */
export function searchServices(query: string, list: readonly KnownService[] = KNOWN_SERVICES): KnownService[] {
  const q = query.trim().toLowerCase();
  if (!q) return [...list];
  const words = q.split(/\s+/);
  const rank = (k: KnownService) => {
    const hay = `${k.name} ${k.port} ${k.proto} ${k.label}`.toLowerCase();
    if (!words.every((w) => hay.includes(w))) return -1;
    if (k.name === q || String(k.port) === q) return 0;
    if (k.name.startsWith(q) || String(k.port).startsWith(q)) return 1;
    return 2;
  };
  return list
    .map((k, i) => ({ k, i, r: rank(k) }))
    .filter((x) => x.r >= 0)
    .sort((a, b) => a.r - b.r || a.i - b.i)
    .map((x) => x.k);
}

/**
 * What a search box that matched nothing still says: "8081" is a port,
 * "8081 webmin" or "webmin 8081" a port and a name, "webmin" just a name.
 */
export function parseCustom(query: string): { port: number | null; name: string } {
  let port: number | null = null;
  const name: string[] = [];
  for (const w of query.trim().split(/\s+/).filter(Boolean)) {
    const n = /^\d{1,5}$/.test(w) ? Number(w) : NaN;
    if (port === null && n >= 1 && n <= 65535) port = n;
    else name.push(w);
  }
  return { port, name: name.join(' ') };
}
