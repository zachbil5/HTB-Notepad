---
type: playbook
id: enumeration
phases: [enum]
---
# Enumeration

Habits that apply whatever services you find. Each service note has its own playbook too.

## Have you looked at every open service, not just the first interesting one?
why: The intended path often goes through the least exciting port.
hint: Which open port have you spent the least time on?
hint: Give every service a quick first look before going deep on one.
hint: Breadth-first enumeration: one service note per port, each with its own playbook.

## Which services allow access without credentials?
why: Anonymous or guest access is a common source of the first useful information.
learn: [hacktricks]
hint: Have you tried each service with no password, or as guest or anonymous?
hint: Test anonymous, guest and null logins on every service that has a login.
hint: Unauthenticated access: anonymous FTP, null SMB sessions, open databases.

## What usernames, emails or naming patterns have you collected so far?
why: Names found in one place are often valid somewhere else. Keep them in the box's loot note.
hint: Where have you seen a person's name, an email or an account so far?
hint: Collect names from web pages, file metadata, shares and banners into one list.
hint: Username enumeration and wordlists built from what the target tells you.

## Have you researched each exact version for publicly known issues?
why: Matching the precise version (not just the product) avoids chasing issues that don't apply.
learn: [cve, nvd]
hint: Do you have an exact version number for each product, not just its name?
hint: Search advisories for that exact version and check whether each one applies.
hint: CVE and NVD lookups; exploit databases such as searchsploit.

## What will you try next if your current lead doesn't pan out?
why: Writing down the next two options stops you tunnelling on one idea for hours.
hint: How long have you been on the current idea without new information?
hint: Write down two other leads now, while you still remember the details.
hint: Timeboxing: set a limit, then move to the next lead in your list.
