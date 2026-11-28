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
hint: Which credentials in your loot belong to a Windows account?
hint: Test each collected pair against WinRM and RDP.
hint: Credential checks with netexec; logging in with evil-winrm or an RDP client.

## Which users or groups are allowed to connect remotely?
why: Remote Management Users and Remote Desktop Users membership is worth checking against your user list.
learn: [hacktricks]
hint: Is your user in a group that may log in remotely?
hint: Compare your user list with the Remote Management Users and Remote Desktop Users groups.
hint: Group membership via LDAP or net commands; BloodHound shows it as edges.
