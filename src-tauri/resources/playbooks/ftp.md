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

## Which files can you read, and can you upload?
why: Uploaded files matter most if the same folder is served by another service.

## Is any FTP folder also served by another service, such as the website?
why: Overlapping folders connect two services that look unrelated.

## Have you checked the exact FTP server version for known issues?
learn: [cve, nvd]
