# HTB Notepad

The language of working a Hack The Box machine with this app: what you attack, what you record along the way, and what you keep for next time.

## Working a box

**Vault**:
The folder of Markdown notes the app works on, holding every box, playbook and technique.
_Avoid_: Workspace, project

**Box**:
One target machine and everything recorded about it.
_Avoid_: Machine, target, host

**Phase**:
The kind of work you're doing on a box now: recon, enum, foothold, privesc or retro.
_Avoid_: Stage, status

**Milestone**:
User or Root: access you gained on a box, stamped with the time you got it. A box is in a phase; it reaches a milestone.
_Avoid_: Phase, flag

**Profile**:
The attack VM's environment, Parrot or Kali, which supplies values such as wordlist paths.
_Avoid_: User profile, account

**Retired**:
Hack The Box has withdrawn the box from active play, so a writeup may be exported.
_Avoid_: Finished, archived, owned

## What you record

**Service note**:
The note for one open port on a box.
_Avoid_: Service card, port note

**Timeline**:
A box's dated log, which the app only ever adds to.
_Avoid_: History, journal

**Lead**:
A timeline entry for a clue worth following.
_Avoid_: Finding

**Dead end**:
A timeline entry for something you tried that didn't work, and why.
_Avoid_: Failure

**Finding**:
A weakness written up in a box's report, with optional severity, control and technique. A lead or a found step can become a finding, but isn't one until you write it up.
_Avoid_: Lead, found step, issue

**Evidence**:
Output from a tool other than nmap, kept word for word and linked from a box or service note. A finding's supporting text is also labelled "evidence"; say "a finding's evidence" for that.
_Avoid_: Scan, attachment

**Loot**:
The credentials, hashes, users and flags taken from a box. Its values are secret.
_Avoid_: Secrets, credentials (when you mean all of it)

**Flag**:
The string that proves a milestone to Hack The Box. It's part of the loot.
_Avoid_: Milestone

## What you learn from

**Playbook**:
A reusable list of steps for a service or phase, offered when it matches what you're working on.
_Avoid_: Checklist, methodology, guide

**Step**:
One question in a playbook, marked todo, done, skipped or found on each box.
_Avoid_: Task, check

**Found**:
The state of a step whose question turned something up.
_Avoid_: Finding

**Hint**:
A nudge on a step, revealed one at a time. Hints the app ships may name a tool but never give a command.
_Avoid_: Answer, solution

**Technique**:
A note about one attack method, shared by every box that links to it.
_Avoid_: Exploit, playbook

**Lesson**:
Something a box's retrospective says to do differently, which can be added to a playbook.
_Avoid_: Takeaway

**Drill**:
A short recall session on ports and your own techniques.
_Avoid_: Quiz, test

**Solved cold**:
Said of a step finished without revealing a hint.
_Avoid_: Unaided, hint-free

**Independence**:
How often you solve steps cold, and whether you need fewer hints over time.
_Avoid_: Progress, score
