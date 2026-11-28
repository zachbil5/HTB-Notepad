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
hint: What would a developer have had to install to build this site?
hint: Response headers, cookies, file extensions and page footers often name the stack.
hint: Technology fingerprinting with whatweb or a browser extension such as Wappalyzer.

## Does the server respond differently to other hostnames?
why: Virtual hosts are common on HTB; a second site can be completely different from the first.
learn: [owasp-wstg, htb-academy]
hint: Does the site look the same when you reach it by IP and by name?
hint: Send requests with different Host headers and compare the responses.
hint: Virtual host fuzzing with ffuf or gobuster and a subdomain wordlist.

## What content exists that isn't linked from the homepage?
why: Unlinked directories, backup files and admin pages are frequent finds.
learn: [owasp-wstg, seclists]
hint: What would an admin leave on a server and forget to link?
hint: Brute-force directories and files, including backup and config extensions.
hint: Content discovery with gobuster or ffuf and a SecLists wordlist.

## What do the page source, scripts and response headers reveal?
why: Comments, API routes, version strings and hostnames often leak here.
learn: [owasp-wstg]
hint: Have you read the source of every page, not only the rendered page?
hint: Look for comments, JavaScript files, API paths and version strings.
hint: Manual review in the browser's developer tools, or with a proxy such as Burp Suite.

## Where does the application accept input, and how does it handle it?
why: Forms, parameters, uploads and APIs are where application flaws live. Map them before testing anything.
learn: [owasp-wstg]
hint: Which parameters, forms and uploads have you seen so far?
hint: Map every input, then see how each one reacts to unexpected values.
hint: Input testing through an intercepting proxy such as Burp Suite (OWASP WSTG input validation).

## Is there a login, and what is documented about that product's default accounts?
why: Vendor documentation often lists default credentials that were never changed.
learn: [owasp-wstg]
hint: Is the login page for a product you can name?
hint: Look up that product's documentation for default or example accounts.
hint: Default credentials; SecLists has lists of vendor defaults.
