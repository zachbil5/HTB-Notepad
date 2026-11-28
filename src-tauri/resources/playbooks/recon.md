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
hint: How many ports did your last scan actually check?
hint: Scan all 65535 TCP ports once, then look closely at the ones that answered.
hint: Full-range port scanning: nmap's port-range and timing options (see the Nmap guide).

## Which services and exact versions are running?
why: Versions point you at the right documentation and at publicly known issues.
learn: [nmap-book]
hint: Do you know the product and version on each open port, or only the port number?
hint: Probe the open ports for service banners and versions, and run the default scripts.
hint: Service and version detection with nmap's NSE default scripts.

## Are there UDP services worth a look?
why: Some services only listen on UDP and are often overlooked.
learn: [nmap-book]
hint: Has anything you scanned so far been UDP?
hint: UDP scans are slow, so check the most common UDP ports first.
hint: UDP scanning in nmap; SNMP (161) and DNS (53) are common finds.

## Does the target reveal hostnames or a domain name?
why: Many boxes serve different content per hostname. Add what you find to the box so the hosts-file line stays current.
learn: [htb-academy]
hint: Did anything redirect you, or name a host in a certificate or banner?
hint: Look at HTTP redirects, TLS certificate names and service banners for names.
hint: Virtual hosting and the hosts file; certificate subject and SAN fields.

## What does the mix of services suggest about the box's role?
why: A web server with a database points somewhere different from a domain controller. Forming a hypothesis early keeps enumeration focused.
hint: If you had to guess what this machine does for a company, what would it be?
hint: Group the services: web stack, file sharing, directory services, databases.
hint: Service fingerprinting as threat modelling: each role has its usual weak spots.
