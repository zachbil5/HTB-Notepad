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
hint: What does the full SSH banner say, word for word?
hint: Match the OpenSSH package version to the distro release that shipped it.
hint: Banner grabbing; distro package listings for OpenSSH versions.

## Which authentication methods does the server accept?
why: Key-only servers need a different path from ones that accept passwords.
learn: [hacktricks]
hint: Does the server ask for a password, or only accept keys?
hint: Check which authentication methods the server offers before you try anything.
hint: SSH authentication methods; nmap's ssh-auth-methods script.

## Do you have credentials or keys from elsewhere that might work here?
why: Reused passwords and leaked keys are a common way in.
hint: Which credentials in your loot have you not tried here yet?
hint: Try each collected username and password pair, and any private keys you found.
hint: Password reuse and private key files (id_rsa and similar).
