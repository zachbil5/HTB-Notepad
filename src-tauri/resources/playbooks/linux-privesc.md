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
hint: Have you asked the system what you may run as another user?
hint: List your sudo rules and look up each allowed program.
hint: Sudo rules and GTFOBins entries for the allowed binaries.

## Which files have special permissions or capabilities?
why: Unusual SUID binaries or capabilities stand out once you know what's normal.
learn: [gtfobins, hacktricks]
hint: Which programs run as their owner rather than as you?
hint: Find SUID and SGID files and binaries with capabilities, then compare with a normal install.
hint: SUID/SGID and Linux capabilities; find, getcap and GTFOBins.

## What runs on a schedule or as a service under a privileged account?
why: Scheduled jobs and services that use writable files or paths are frequent routes.
learn: [hacktricks]
hint: What on this box runs without anyone logging in?
hint: Read cron entries and service definitions, then watch for processes that start on a timer.
hint: Cron jobs, systemd timers and pspy for watching processes.

## Are there credentials in config files, history, backups or environment variables?
why: Password reuse between applications and system users is common.
hint: Where would this box's applications keep their passwords?
hint: Search config files, shell history, backups and environment variables for secrets.
hint: Credential hunting: grep through /etc, /opt, /var/www and home folders; linPEAS automates it.

## Which services are listening only on localhost?
why: Internal-only services are often less hardened than public ones.
hint: Is anything listening that your port scan couldn't see?
hint: List listening sockets and compare them with your external scan.
hint: Local sockets with ss or netstat; port forwarding over SSH to reach them.

## Is the kernel or a key package unusually old?
why: Check versions against known issues, but treat kernel exploits as a last resort on HTB.
learn: [cve, nvd]
hint: How old is this kernel compared with the distro release?
hint: Check the kernel and key packages (sudo, polkit) against known issues, but only after the other checks.
hint: Kernel and package version checks; linux-exploit-suggester lists candidates.
