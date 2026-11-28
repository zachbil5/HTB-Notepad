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
hint: Are Kerberos, LDAP and DNS all open on this host?
hint: Read the domain name from LDAP, SMB or the TLS certificate.
hint: Domain controller fingerprinting with nmap's LDAP scripts or netexec.

## What can be queried without credentials?
why: Some directories allow anonymous queries that list users and groups.
learn: [hacktricks]
hint: Have you tried LDAP and RPC with no credentials?
hint: Try an anonymous LDAP bind and a null RPC session.
hint: Anonymous LDAP queries with ldapsearch; null sessions with rpcclient.

## Which user accounts can you discover or confirm?
why: A user list turns guessing into targeted testing.
learn: [htb-academy]
hint: Where could a list of account names come from on this box?
hint: Confirm candidate names through Kerberos, which answers differently for real users.
hint: Kerberos user enumeration with kerbrute; RID cycling with netexec.

## Which account settings commonly misconfigured in AD labs apply here?
why: HTB Academy's AD modules cover the account and Kerberos settings that come up most often.
learn: [htb-academy, hacktricks]
hint: Do any accounts skip pre-authentication, or have a service name set?
hint: Look for accounts with Kerberos pre-auth disabled and accounts with SPNs.
hint: AS-REP roasting and Kerberoasting with Impacket; graphing with BloodHound.
