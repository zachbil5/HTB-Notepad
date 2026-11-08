---
type: playbook
id: remote-access
services: [ms-wbt-server, wsman, wsmans, winrm]
ports: [3389, 5985, 5986]
---
# Remote access (RDP / WinRM)

These are usually ways to log in once you have credentials.

## Which of your collected credentials might work here?
learn: [htb-academy]

## Which users or groups are allowed to connect remotely?
why: Remote Management Users and Remote Desktop Users membership is worth checking against your user list.
learn: [hacktricks]
