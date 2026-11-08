# Welcome to HTB Notepad

This vault is a plain folder of **markdown** files, so you own your notes.

## Layout

- `boxes/`: one folder per machine (workspace, timeline, loot)
- `techniques/`: reusable knowledge, linked with [[Wikilinks]]
- `playbooks/`: enumeration checklists (seeded in M2)
- `profiles/`: Parrot / Kali environment settings
- `templates/`: new-box and retrospective templates

## Shortcuts

- `Ctrl+K`: search notes and text, run commands
- `Ctrl+click` a [[link]]: open it (or create it as a technique note)
- `Ctrl+Shift+B`: new box workspace
- `Ctrl+L`: log to the current box's timeline (note, finding, dead end, command, output)
- `Ctrl+I`: import nmap output (paste, or from the shared-folder inbox)
- `Ctrl+G`: show or hide the playbook guide
- `Ctrl+N`: new note in the selected folder
- `Ctrl+Shift+N`: new folder
- `Ctrl+S`: save now (autosave runs as you type)
- `Ctrl+F`: find in note
- `Ctrl+O`: open another vault
- `Ctrl+,`: theme and effects

> Keep this vault out of cloud-sync folders, and never share it with your attack VM.

---

```bash
nmap -sC -sV -oA scans/initial 10.10.10.10
```
