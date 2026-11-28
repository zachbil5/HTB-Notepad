---
type: playbook
id: databases
services: [mysql, ms-sql-s, postgresql, mongodb, redis]
ports: [1433, 3306, 5432, 6379, 27017]
---
# Databases

## Is the database reachable without credentials, or with documented defaults?
learn: [hacktricks]
hint: Does the database accept a connection before you give it a password?
hint: Try the product's documented default account and an empty password.
hint: Database clients (mysql, psql, mssqlclient) and vendor default accounts.

## Do credentials found elsewhere on the box work here?
why: Application config files often contain database credentials.
hint: Have you found an application config file yet?
hint: Look in web app configs for database connection settings, then try them here.
hint: Config files such as wp-config.php, .env and web.config.

## What data is stored: users, password hashes, configuration?
why: Hashes and app settings frequently lead to the next foothold.
hint: Which tables would an application need to log its users in?
hint: List the databases and tables, then look for users, hashes and settings.
hint: Schema enumeration (information_schema) and hash cracking with hashcat or john.

## What privileges does your database account have?
why: Highly privileged database accounts can affect more than just the data.
learn: [hacktricks]
hint: What can your database user do besides read tables?
hint: Check your account's roles and server-level permissions.
hint: Database privileges: file read/write, command execution features, linked servers.
