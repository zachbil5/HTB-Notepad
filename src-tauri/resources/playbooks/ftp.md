---
type: playbook
id: ftp
services: [ftp, ftps]
ports: [21]
---
# FTP

## Is anonymous login allowed?
why: Anonymous FTP is still common on easier boxes.
learn: [hacktricks, htb-academy]
hint: What happens if you log in with no real account?
hint: Try the documented anonymous account before anything else.
hint: Anonymous FTP; nmap's ftp-anon script reports it during a scan.

## Which files can you read, and can you upload?
why: Uploaded files matter most if the same folder is served by another service.
hint: Have you listed every folder, including hidden files?
hint: Download what you can, then test whether the server accepts a harmless file.
hint: FTP client commands for listing, downloading and uploading.

## Is any FTP folder also served by another service, such as the website?
why: Overlapping folders connect two services that look unrelated.
hint: Do any file names on FTP look like pages or assets on the website?
hint: Upload a harmless test file and look for it through the other service.
hint: Shared web roots: an upload path that the web server also serves.

## Have you checked the exact FTP server version for known issues?
learn: [cve, nvd]
hint: Did the FTP banner name a product and version?
hint: Compare that exact version against advisories; some FTP servers had backdoored releases.
hint: CVE and NVD lookups; searchsploit for the product name.
