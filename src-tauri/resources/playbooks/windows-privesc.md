---
type: playbook
id: windows-privesc
phases: [privesc]
os: [windows]
---
# Windows privilege escalation

## What privileges and group memberships does your user have?
why: Certain privileges and groups are well-known escalation paths.
learn: [htb-academy, hacktricks]
hint: Which privileges does your token hold, enabled or not?
hint: List your privileges and groups and look up any that stand out.
hint: Token privileges such as SeImpersonate and SeBackup; whoami lists them.

## Are there stored credentials in files, the registry or saved credential stores?
why: Admins and applications often leave passwords behind.
learn: [hacktricks]
hint: Where would an admin or installer have left a password?
hint: Check unattended install files, the registry, PowerShell history and saved credentials.
hint: Credential hunting with cmdkey, PowerShell history and winPEAS.

## Which services run with high privileges, and how are they configured?
why: Service permissions and paths are frequent misconfigurations.
learn: [hacktricks]
hint: Which services run as SYSTEM, and could you change any part of them?
hint: Check service permissions, unquoted paths and writable service binaries.
hint: Service misconfigurations: sc, icacls, and PowerUp or winPEAS.

## Is any unusual or outdated software installed?
why: Third-party software running as SYSTEM is worth checking against known issues.
learn: [cve, lolbas]
hint: What is installed that a fresh Windows install wouldn't have?
hint: List installed programs and check each version against known issues.
hint: Installed software in Program Files and the registry; CVE lookups.

## Which services are listening only locally?
why: Internal services are often less hardened than public ones.
hint: Is anything listening on 127.0.0.1 that your scan didn't show?
hint: List listening ports and match them to their processes.
hint: netstat with process IDs, and port forwarding with chisel or SSH.
