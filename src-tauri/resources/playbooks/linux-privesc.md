---
type: playbook
id: linux-privesc
phases: [privesc]
os: [linux]
---
# Linux privilege escalation

## What is your user allowed to run with elevated privileges?
why: Sudo rules are one of the most common routes on HTB.
learn: [gtfobins, htb-academy]

## Which files have special permissions or capabilities?
why: Unusual SUID binaries or capabilities stand out once you know what's normal.
learn: [gtfobins, hacktricks]

## What runs on a schedule or as a service under a privileged account?
why: Scheduled jobs and services that use writable files or paths are frequent routes.
learn: [hacktricks]

## Are there credentials in config files, history, backups or environment variables?
why: Password reuse between applications and system users is common.

## Which services are listening only on localhost?
why: Internal-only services are often less hardened than public ones.

## Is the kernel or a key package unusually old?
why: Check versions against known issues, but treat kernel exploits as a last resort on HTB.
learn: [cve, nvd]
