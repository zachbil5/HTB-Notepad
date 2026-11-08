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

## Are there stored credentials in files, the registry or saved credential stores?
why: Admins and applications often leave passwords behind.
learn: [hacktricks]

## Which services run with high privileges, and how are they configured?
why: Service permissions and paths are frequent misconfigurations.
learn: [hacktricks]

## Is any unusual or outdated software installed?
why: Third-party software running as SYSTEM is worth checking against known issues.
learn: [cve, lolbas]

## Which services are listening only locally?
why: Internal services are often less hardened than public ones.
