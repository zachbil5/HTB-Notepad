---
type: playbook
id: active-directory
services: [ldap, ldapssl, kerberos-sec, kpasswd5, globalcatldap, globalcatldapssl]
ports: [88, 389, 464, 636, 3268, 3269]
---
# Active Directory

## Is this a domain controller, and what is the domain name?
why: The domain name is needed for almost everything that follows.
learn: [htb-academy, hacktricks]

## What can be queried without credentials?
why: Some directories allow anonymous queries that list users and groups.
learn: [hacktricks]

## Which user accounts can you discover or confirm?
why: A user list turns guessing into targeted testing.
learn: [htb-academy]

## Which account settings commonly misconfigured in AD labs apply here?
why: HTB Academy's AD modules cover the account and Kerberos settings that come up most often.
learn: [htb-academy, hacktricks]
