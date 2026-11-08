---
type: playbook
id: dns
services: [domain]
ports: [53]
---
# DNS

## Does the server answer authoritatively for the box's domain?
learn: [hacktricks, htb-academy]

## Does it reveal additional hostnames for that domain?
why: Extra hostnames often point to other virtual hosts or internal services.
learn: [hacktricks]

## Do any records (TXT, MX, SRV) leak useful information?
why: Records sometimes name internal hosts, mail servers or services.
learn: [hacktricks]
