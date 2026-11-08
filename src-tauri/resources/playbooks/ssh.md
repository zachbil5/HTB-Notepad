---
type: playbook
id: ssh
services: [ssh]
ports: [22]
---
# SSH

SSH is usually how you log in after finding credentials, not where the vulnerability is.

## What do the version banner and host keys tell you about the OS?
why: The OpenSSH package version often maps to a specific distro release.
learn: [hacktricks]

## Which authentication methods does the server accept?
why: Key-only servers need a different path from ones that accept passwords.
learn: [hacktricks]

## Do you have credentials or keys from elsewhere that might work here?
why: Reused passwords and leaked keys are a common way in.
