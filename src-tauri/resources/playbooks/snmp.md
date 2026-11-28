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
hint: What community string would a lazy admin leave in place?
hint: Try the default community strings, then a short wordlist.
hint: SNMP community brute-forcing with onesixtyone and a SecLists list.

## What does SNMP reveal about processes, users, software and network interfaces?
why: Process arguments and installed software lists can leak credentials and versions.
learn: [hacktricks]
hint: Have you walked the whole tree, or only the system information?
hint: Walk the MIB and read the process list and its command-line arguments.
hint: SNMP walking with snmpwalk or snmp-check; process arguments in the host resources MIB.
