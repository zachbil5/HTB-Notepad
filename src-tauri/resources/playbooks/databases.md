---
type: playbook
id: databases
services: [mysql, ms-sql-s, postgresql, mongodb, redis]
ports: [1433, 3306, 5432, 6379, 27017]
---
# Databases

## Is the database reachable without credentials, or with documented defaults?
learn: [hacktricks]

## Do credentials found elsewhere on the box work here?
why: Application config files often contain database credentials.

## What data is stored: users, password hashes, configuration?
why: Hashes and app settings frequently lead to the next foothold.

## What privileges does your database account have?
why: Highly privileged database accounts can affect more than just the data.
learn: [hacktricks]
