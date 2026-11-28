---
type: playbook
id: dns
services: [domain]
ports: [53]
---
# DNS

## Does the server answer authoritatively for the box's domain?
learn: [hacktricks, htb-academy]
hint: Have you asked this server about the domain you found?
hint: Query the server directly for the domain's SOA and NS records.
hint: Authoritative DNS queries with dig or nslookup.

## Does it reveal additional hostnames for that domain?
why: Extra hostnames often point to other virtual hosts or internal services.
learn: [hacktricks]
hint: Would this server hand over its whole zone if you asked?
hint: Try a zone transfer, then brute-force subdomains if it is refused.
hint: Zone transfers (AXFR) and subdomain brute-forcing with dig, dnsrecon or gobuster dns.

## Do any records (TXT, MX, SRV) leak useful information?
why: Records sometimes name internal hosts, mail servers or services.
learn: [hacktricks]
hint: Have you looked at record types other than A?
hint: Query TXT, MX and SRV records and note every name and value.
hint: DNS record types; SRV records reveal services such as Kerberos and LDAP.
