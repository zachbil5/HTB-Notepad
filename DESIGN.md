# HTB Notepad: design

A local-first, methodology-driven notebook for Hack The Box: guided enumeration, structured capture of findings, and a learning loop that improves your playbooks over time.

This file holds the decisions, the architecture, the vault's layout and the performance budgets. The rest is split by what you need:

- [CONTEXT.md](CONTEXT.md): what the domain words mean
- [docs/feature-map.md](docs/feature-map.md): which files each feature lives in
- [docs/features.md](docs/features.md): how each feature behaves, and why
- [docs/security.md](docs/security.md): the threat model, the controls and where they live
- [docs/development.md](docs/development.md): commands, code rules and tests

## Decisions

| Area | Choice |
|---|---|
| Platform | Tauri v2 desktop app on the Windows host |
| UI | Svelte 5 + TypeScript |
| Editor | CodeMirror 6, Obsidian-style live preview |
| Backend | Thin Rust layer: file I/O, parsing, indexing, ingest |
| Storage | Markdown files are the source of truth; SQLite + FTS5 is a rebuildable index |
| Attack env | Parrot OS VM (default) or Kali VM on the same PC, chosen via [environment profiles](docs/features.md#environment-profiles) |
| Tool integration (v1) | Copy commands out, paste or import output back in. No command execution. |
| VM bridge | Optional shared-folder **inbox** for nmap XML and other output ([hardened](docs/security.md#shared-folder-inbox)) |
| Other tools' output | Stored as inert evidence, not parsed; only hostnames are taken from dig output, after you confirm them ([evidence](docs/features.md#tool-output-as-evidence)) |
| Playbooks | Markdown files seeded with questions, hints and links, never commands; you add your own |

## Architecture

```
┌──────────── Tauri app (Windows host) ────────────┐
│ UI (Svelte 5, src/): editor, box workspace,      │
│ playbook guide, loot, command palette (Ctrl+K)   │
├──────── IPC: narrow, typed Tauri commands ───────┤
│ Rust core (src-tauri/src/)                       │
│  commands/  the IPC surface                      │
│  features   boxes, playbook, scan, loot, …       │
│  vault/     read and write notes, atomic saves   │
│  pure core  parsing, validation, rendering       │
└──────────────────────────────────────────────────┘
          ▲ clipboard / inbox (untrusted)
     Parrot / Kali VM
```

The frontend never touches the filesystem directly. Every operation goes through a small set of Rust commands. The layers and what each may import are in [docs/development.md](docs/development.md#layers).

## Vault layout

```
vault/
  boxes/<Name>/
    box.md            metadata in frontmatter, then your notes
    timeline.md       append-only log
    loot.md           credentials, hashes, users and flags, plus your notes
    services/<port>-<svc>.md
    findings.md       the report, once it has a finding
    retro.md          the retrospective, once the box reaches Retro
    scans/            imported, sanitized scan files and tool output (evidence)
  techniques/*.md
  playbooks/*.md
  profiles/parrot.md, kali.md
  templates/*.md
  Welcome.md          the getting-started page
  drills.md           drill schedule, created on the first grade
  .index/index.db     cache (gitignored, rebuildable)
  .trash/             deleted boxes, notes and folders, kept until you empty it by hand
```

Saves are atomic: write to a temp file, fsync, then rename. Commands that change vault files run one at a time (a vault-wide write lock), because most of them read a note, change it and write it back.

### box.md frontmatter

```yaml
---
type: box
name: Lame
ip: 10.10.10.3
domain: lame.htb
hosts: [dev.lame.htb]
os: linux            # linux | windows | other
difficulty: easy     # easy | medium | hard | insane | unknown
profile: parrot      # parrot | kali
phase: foothold      # recon | enum | foothold | privesc | retro
user_owned: 2026-11-08T02:19:26-05:00   # empty until owned
root_owned:
retired: false
created: 2026-11-08T02:19:25-05:00
vars:
  LPORT: 4444
---
```

- **Strict subset:** frontmatter is parsed by a strict YAML subset (`src-tauri/src/frontmatter.rs`): scalars, inline lists, and one-level maps or lists. Anchors, aliases, tags and multi-line strings are rejected, so YAML bombs aren't possible.
- **Validation on read:** every value is re-validated each time the file is read, so a bad hand edit (e.g. `ip: 10.10.10.3;id`) shows an error banner instead of reaching a command. Fixing the file clears it.
- **Hand edits are kept:** keys you add yourself survive app updates.
- **Templates:** the body comes from `templates/new-box.md` if the vault has one (placeholders `{{NAME}} {{IP}} {{DOMAIN}} {{OS}} {{DIFFICULTY}} {{DATE}}`), otherwise from a built-in template.

### timeline.md

Append-only from the app; you can still edit it by hand. Each entry looks like this:

```
### 2026-11-08 02:19 · foothold · output

<text, or a code block for command/output>
```

- **Kinds:** `created`, `phase`, `milestone` and `evidence` (automatic), and `note`, `lead` (`finding` in older timelines), `dead end`, `command`, `output` (quick log, Ctrl+L).
- **Pasted output:** stripped of ANSI/OSC escape sequences and control characters, and wrapped in a fence longer than any backtick run inside it, so it can't break out of the code block.

## Performance budgets

- Cold start under 500 ms, switching boxes under 50 ms.
  - Measured 2026-11-14 (release build, 1,000-note vault, boot screen off, ms after the process starts; medians of 7 runs):

    | Step | ms |
    |---|---|
    | WebView2 up, page starts loading | ~260 |
    | Bundle loaded, app mounted (frame and empty sidebar painted) | ~305 |
    | Isolation iframe loaded and our hook set | ~340 |
    | Isolation "ready" reaches the page (IPC calls queue until then) | **~1,300** |
    | `open_last_vault` in Rust (index open + sync) | 21 (warm index) / 214 (index rebuilt) |
    | `list_tree` | 6 |
    | Tree painted | **~1,370** |

  - The second away from the app is not encryption or Rust. Tauri's isolation script checks for our hook on a 50 ms `setTimeout` before it posts "ready". The isolation iframe is hidden (`display: none`), so Chromium treats it as a background frame and lines its timers up to 1-second wake-ups. The 50 ms poll fires about 1 s late, in about 90% of launches. `--disable-renderer-backgrounding` and `--disable-backgrounding-occluded-windows` made no difference.
  - **Fix:** the main window sets `additionalBrowserArgs` in `tauri.conf.json` to Tauri's own Windows defaults (`--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection`, which setting the option replaces) plus `--disable-background-timer-throttling`. Measured with nothing attached to the webview, 7 runs each: the vault reaches the frontend at a median of **413 ms** (7 of 7 fast), against 1,385 ms without it (5 of 7 stalled). Isolation stays on. The cost is that the app's timers keep full speed while it's minimised; the inbox poll already stops when the window is hidden, and the rest are short one-off delays.
  - Measuring: `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` adds to these arguments rather than replacing them, so a `--remote-debugging-port` run keeps the fix.
  - The marks behind these numbers stay in the code: `startup:*` performance marks (`src/lib/core/startup.ts`, `isolation/index.js`) and Rust timings printed to stderr when `HTB_TIMINGS` is set (`src-tauri/src/startup.rs`).
- FTS search under 50 ms across 1,000+ notes.
- Typing latency under 16 ms.
  - Notes over 2 MB, or with a block of more than 2,000 lines with no blank line between them (an unfenced tool dump), open as plain text without live preview. The markdown parser is roughly quadratic inside one huge paragraph, and an 8,000-line block cost 363 ms per keystroke.
- The inbox is polled only after an inbox folder has been set.
- Indexing is incremental and runs off the UI thread.
- Effects: a separate layer, toggleable, honours `prefers-reduced-motion`, no idle CPU/GPU use.
