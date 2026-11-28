---
type: playbook
id: smb
services: [microsoft-ds, netbios-ssn, smb]
ports: [139, 445]
---
# SMB

## Which shares exist, and can you list them without credentials?
why: Null or guest sessions are a classic source of early information.
learn: [htb-academy, hacktricks]
hint: Have you tried listing shares with no username at all?
hint: Try a null session and a guest login before you need credentials.
hint: SMB share enumeration with smbclient, smbmap or netexec.

## What can you read in each accessible share, and can you write anywhere?
why: Config files, scripts and backups in shares often contain credentials. Write access changes what's possible.
learn: [hacktricks]
hint: Have you opened every share you can reach, including the dull-looking ones?
hint: Download what you can read, and test whether each share accepts a file.
hint: Recursive share listing and write checks with smbclient or smbmap.

## What does SMB reveal about the host?
why: OS version, hostname and domain name help you choose the next steps.
learn: [hacktricks]
hint: Do you know the host's name, domain and OS version yet?
hint: SMB negotiation and NSE scripts report OS, hostname and domain details.
hint: SMB OS discovery with nmap scripts, enum4linux-ng or netexec.

## Have you checked the exact SMB or Samba version for known issues?
learn: [cve, nvd]
hint: Which SMB dialect and Samba version did the host report?
hint: Compare that exact version against advisories, especially old Samba releases.
hint: CVE and NVD lookups; nmap's SMB vulnerability scripts.
