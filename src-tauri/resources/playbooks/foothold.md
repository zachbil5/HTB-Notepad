---
type: playbook
id: foothold
phases: [foothold]
---
# Foothold

## What is your most promising lead, and why?
why: Writing the reasoning down makes it easier to spot a weak assumption.
hint: Which finding so far would surprise the box's admin most?
hint: Rank your leads by how directly each could give you code execution or credentials.
hint: Attack-path reasoning: link each finding to the step it enables next.

## What is the smallest test that would confirm it?
why: Confirming a theory cheaply beats building something elaborate on a guess.
hint: What single request would prove or disprove your theory?
hint: Test with something harmless and visible before trying a full payload.
hint: Proof-of-concept testing: harmless markers, timing differences, out-of-band callbacks.

## Once you have a shell, how will you make it stable and usable?
why: A fragile shell costs time on every later step.
learn: [htb-academy]
hint: Can you use tab completion and Ctrl+C in your shell without losing it?
hint: Upgrade to a full TTY, or switch to SSH if you can get a key or password.
hint: TTY upgrades (the python pty module, stty) and listener wrappers such as rlwrap.

## Which account did you land as, and what can it access?
why: Your starting user's groups, files and permissions shape the whole next phase.
hint: Who are you on this box, and which groups are you in?
hint: List your user's groups, home folder and the files it owns or can write.
hint: Local enumeration with id or whoami, and a look at readable app folders.

## How will you get your tools onto the target?
why: Most footholds need a file on the box — a shell, a static binary, an enumeration script — before the next step.
learn: [hacktricks]
hint: Can the target reach back to a server you control to pull a file?
hint: Host the file on your attack box, then fetch it from the target with a single command.
hint: File transfer via impacket-smbserver or a Python HTTP server, pulled with a UNC path, certutil or wget.

## For each command, are you clear which machine it runs on and as whom?
why: Most wasted time comes from running a target command on your own box, or sending a credential in the wrong format.
hint: Does this line run on your attack box or on the target, and which account does it use?
hint: Keep listeners and file servers on your box; run shells and enumeration on the target.
hint: Mind credential formats: DOMAIN/user vs DOMAIN\user, and SQL auth vs Windows auth differ per tool.
