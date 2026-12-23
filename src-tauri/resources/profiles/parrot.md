---
type: profile
id: parrot
name: Parrot Security
vars:
  LHOST:
  WL_DIRS: /usr/share/seclists/Discovery/Web-Content/raft-medium-directories.txt
  WL_SUBDOMAINS: /usr/share/seclists/Discovery/DNS/subdomains-top1million-5000.txt
  WL_USERS: /usr/share/seclists/Usernames/xato-net-10-million-usernames.txt
  WL_PASSWORDS: /usr/share/wordlists/rockyou.txt
  INBOX: /mnt/htb-inbox
  HOSTS_CMD: echo '{{IP}} {{HOSTS}}' | sudo tee -a /etc/hosts
---
# Parrot Security profile

Variables here are available in every playbook command as `{{NAME}}`. Box variables override them.

- **LHOST:** set this to your `tun0` address after connecting to the HTB VPN (it changes between sessions).
- **Wordlists:** SecLists paths assume `sudo apt install seclists`. Check that the paths exist on your install, and adjust them if not.
- **rockyou:** may ship compressed as `rockyou.txt.gz`.
- **INBOX:** the shared-folder mount point inside the VM. The safe mount options are under "Shared-folder inbox" in docs/security.md in the app's repository.
- **HOSTS_CMD:** the command the box header copies to add the box to `/etc/hosts`. `{{IP}}` and `{{HOSTS}}` (domain plus extra hosts) are filled in from the box.
