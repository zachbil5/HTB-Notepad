---
type: playbook
id: web
services: [http, https, http-proxy, http-alt, https-alt]
ports: [80, 443, 8000, 8080, 8443]
---
# Web service

## What is the site built with, and which versions?
why: Frameworks, CMSs and servers each have their own documentation, defaults and history of issues.
learn: [owasp-wstg, hacktricks]

## Does the server respond differently to other hostnames?
why: Virtual hosts are common on HTB; a second site can be completely different from the first.
learn: [owasp-wstg, htb-academy]

## What content exists that isn't linked from the homepage?
why: Unlinked directories, backup files and admin pages are frequent finds.
learn: [owasp-wstg, seclists]

## What do the page source, scripts and response headers reveal?
why: Comments, API routes, version strings and hostnames often leak here.
learn: [owasp-wstg]

## Where does the application accept input, and how does it handle it?
why: Forms, parameters, uploads and APIs are where application flaws live. Map them before testing anything.
learn: [owasp-wstg]

## Is there a login, and what is documented about that product's default accounts?
why: Vendor documentation often lists default credentials that were never changed.
learn: [owasp-wstg]
