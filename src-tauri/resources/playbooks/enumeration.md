---
type: playbook
id: enumeration
phases: [enum]
---
# Enumeration

Habits that apply whatever services you find. Each service note has its own playbook too.

## Have you looked at every open service, not just the first interesting one?
why: The intended path often goes through the least exciting port.

## Which services allow access without credentials?
why: Anonymous or guest access is a common source of the first useful information.
learn: [hacktricks]

## What usernames, emails or naming patterns have you collected so far?
why: Names found in one place are often valid somewhere else. Keep them in the box's loot note.

## Have you researched each exact version for publicly known issues?
why: Matching the precise version (not just the product) avoids chasing issues that don't apply.
learn: [cve, nvd]

## What will you try next if your current lead doesn't pan out?
why: Writing down the next two options stops you tunnelling on one idea for hours.
