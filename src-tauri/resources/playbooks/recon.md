---
type: playbook
id: recon
phases: [recon]
---
# Recon

Questions for the first look at a box. Steps start without commands: when you answer one, save the command you used and it becomes copy-ready next time, with `{{IP}}`, `{{DOMAIN}}` and profile variables filled in.

## Which TCP ports are open across the full port range?
why: Default scans only cover common ports, and services on unusual ports are easy to miss.
learn: [nmap-book, htb-academy]

## Which services and exact versions are running?
why: Versions point you at the right documentation and at publicly known issues.
learn: [nmap-book]

## Are there UDP services worth a look?
why: Some services only listen on UDP and are often overlooked.
learn: [nmap-book]

## Does the target reveal hostnames or a domain name?
why: Many boxes serve different content per hostname. Add what you find to the box so the hosts-file line stays current.
learn: [htb-academy]

## What does the mix of services suggest about the box's role?
why: A web server with a database points somewhere different from a domain controller. Forming a hypothesis early keeps enumeration focused.
