# HTB Notepad

A local-first, methodology-driven notebook for Hack The Box. Desktop app for Windows (Tauri v2, Svelte 5, Rust).

You keep one workspace per box. The app guides your enumeration with question-style playbooks, records what you find, and feeds what you learn back into your own methodology. Notes are plain Markdown, so the vault also opens in Obsidian.

> Not affiliated with or endorsed by Hack The Box.

## Features

- **Box workspaces:** IP, hosts, OS, difficulty, a phase tracker (Recon · Enum · Foothold · ◆User · PrivEsc · ◆Root · Retro) and an append-only timeline (Ctrl+L).
- **nmap import:** paste output, or drop XML, normal or grepable files into an optional shared-folder inbox from your attack VM. Each open port becomes a service note with a matching playbook.
- **Other tools' output:** dig, gobuster, enum4linux and the rest come in the same way as evidence: kept verbatim in a note linked from the box or a service, never parsed. Hostnames in dig output are offered as hosts you can tick.
- **Playbooks:** steps written as questions to answer, with a short "why", reference links and a hint ladder for when you're stuck. Save the command you used, and your playbooks grow into your own tested methodology. Variables such as `{{IP}}` are filled in and shell-quoted for you.
- **Loot:** credentials, hashes, users and flags in a masked view. Loot is kept out of search results.
- **Knowledge:** `[[wikilinks]]` between technique notes, backlinks showing which boxes used a technique, and full-text search (Ctrl+K).
- **Learning loop:** a pre-filled retrospective per box, and a vault-wide Summary of boxes owned, times to user and root, and techniques used.
- **Writeup export:** for retired boxes only. Loot values and secret-shaped text are redacted.
- **Parrot OS and Kali profiles** for wordlist paths, `LHOST` and the like.

The app never runs commands. You copy them to your attack VM and bring the output back.

## Security

The attack VM talks to hostile networks, so the app treats everything that comes from it (scan output, pasted text, inbox files) as untrusted. Highlights:

- No shell or generic filesystem access from the webview. The UI can only call a short allowlist of Rust commands, checked again by Tauri's isolation pattern.
- A strict CSP, no raw HTML in rendered Markdown, and XML parsing that refuses DTDs and entities. The only DOCTYPE accepted is nmap's own bare `<!DOCTYPE nmaprun>`.
- The inbox refuses links and reparse points, and you confirm each import after a preview.
- Property tests and `cargo-fuzz` targets cover every parser of untrusted input. CI runs CodeQL, gitleaks, `cargo deny` and `npm audit`.

The threat model and where each control lives in the code are in [docs/security.md](docs/security.md).

Found a vulnerability? Please report it privately through GitHub's **Report a vulnerability** button on the Security tab, not in a public issue.

## Building

Requirements: Windows 11 (WebView2 ships with it), Node 24+ and Rust stable (MSVC toolchain).

```powershell
npm ci
npm run tauri dev      # run with hot reload
npm run tauri build    # release build and installer
```

Tests and checks:

```powershell
npm run check          # type-check the frontend
npm run lint           # lint the frontend
npm test               # security, docs and import-layer tests
cd src-tauri
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo deny check
```

Every development command, including fuzzing, is listed in [docs/development.md](docs/development.md#commands).

## Documentation

- [DESIGN.md](DESIGN.md): decisions, architecture, vault layout and performance budgets.
- [docs/features.md](docs/features.md): how each feature behaves, and why.
- [docs/feature-map.md](docs/feature-map.md): which files each feature lives in.
- [docs/security.md](docs/security.md): the threat model, the controls and where they live in the code.
- [docs/development.md](docs/development.md): commands, code rules and tests.
- [CONTEXT.md](CONTEXT.md): what the domain words mean.
- [Code review, 2026-11-08](docs/reviews/2026-11-08.md): a full review and how each finding was fixed.

Coding agents start at [AGENTS.md](AGENTS.md).

## Using it responsibly

Only use the app on machines you're authorised to attack, such as Hack The Box labs. HTB's rules forbid publishing writeups for active machines, so the app exports writeups only for boxes you've marked as retired.

## Licence

[MIT](LICENSE)
