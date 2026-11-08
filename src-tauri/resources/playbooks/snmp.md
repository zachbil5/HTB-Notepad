---
type: playbook
id: snmp
services: [snmp]
ports: [161]
---
# SNMP

## Which community strings does the device accept?
why: Default community strings are often left unchanged.
learn: [hacktricks, htb-academy]

## What does SNMP reveal about processes, users, software and network interfaces?
why: Process arguments and installed software lists can leak credentials and versions.
learn: [hacktricks]
