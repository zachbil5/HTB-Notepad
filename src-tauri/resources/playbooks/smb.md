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

## What can you read in each accessible share, and can you write anywhere?
why: Config files, scripts and backups in shares often contain credentials. Write access changes what's possible.
learn: [hacktricks]

## What does SMB reveal about the host?
why: OS version, hostname and domain name help you choose the next steps.
learn: [hacktricks]

## Have you checked the exact SMB or Samba version for known issues?
learn: [cve, nvd]
