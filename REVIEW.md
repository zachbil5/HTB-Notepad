# Repo review: 2026-11-08

Scope: the whole repo at `51574fd` (about 10.5k lines: Rust core, Svelte UI, isolation script, Tauri config).

Method:
- Read every Rust module and the security-relevant UI code against DESIGN §6.
- `npm audit` and `cargo clippy -W clippy::pedantic`.
- Benchmarks on a **release build** with a generated vault of 950 notes and 50 boxes, driven over CDP.

Severity is about impact on this app, a single-user local notebook whose main threat is untrusted *content* (scan output, the VM inbox). Effort: S under 1 h, M a few hours, L a day or more.

## Status

- **Batch 1 (security) done:** S1, S2, S3, S4, S5, S6, R5 and H2 are fixed and covered by tests. Without the write lock, the new concurrency test kept only 26 of 200 timeline entries.
- **Batch 2 (efficiency) done:**
  - **E1:** measured, not removed. The first IPC waits for the isolation frame's encrypted round trip. Without isolation the vault opens at about 100 ms after page load; with it, 260–900 ms. The iframe itself is ready at about 110 ms, and turning off site isolation made no difference. Isolation stays (security layer). The app now paints its frame at once: first paint at 80–88 ms, down from 456–1,156 ms.
  - **E2:** notes over 2 MB, or with a block of more than 2,000 lines with no blank line, open as plain text with a banner. The 8,000-line case went from 363 ms to 4.4 ms per keystroke.
  - **E3:** no inbox polling until an inbox is set: 0 calls in 12 s idle, down from 2–3. Config caching was skipped (a read every 5 s only happens with an inbox, and it's cheap).
- **Batch 3 (hard-coded values) done:**
  - **H1:** `schema.ts` is the one frontend source for the choice lists; the box form, stepper and quick log are built from it, and a Rust test compares it with the enums.
  - **H3:** `paths.ts`, also checked by that test; the SQL and scaffold use the Rust constants too.
  - **H4:** `templates/technique.md`, seeded with the starter files.
  - **H5:** the `HOSTS_CMD` profile variable, rendered in Rust; `{{HOSTS}}` is also available to playbooks.
  - **H6:** `timings.ts`.
  - **H7:** `--diff-*` theme tokens.
- **Batch 4 (refactoring) done:**
  - **S7:** `libc::O_NOFOLLOW` (libc was already a dependency).
  - **R2:** `createCopier()`, used by 11 copy buttons in 4 components.
  - **R3:** shared button classes in `app.css`; 214 duplicate lines removed, and components keep only real size differences.
  - **R4:** the `api_types_match_rust_json` test, covering 24 response types. If a field is removed or renamed on either side, the test fails and names it. It's a contract test rather than generated types (ts-rs), so there's no new dependency.
  - **R1:** `App.svelte` went from 1,157 to 790 lines. Sidebar, status bar, welcome screen, effects layer, shortcuts, palette commands and storage are separate files. The data flow stays in App on purpose: its loaders and the editor's flush/mutate are tightly linked, and splitting them would mean passing many props for little gain.
- **Open:** nothing from this review. The dependency audits (`cargo audit`, `cargo deny`) are clean for the Windows build; see Tooling.

## Summary

| ID | Area | Finding | Sev | Effort |
|---|---|---|---|---|
| S1 | Security | Search palette shows loot secrets unmasked | Med | S |
| S2 | Security | Export redaction misses private keys, most hash formats and short secrets | Med | M |
| S3 | Security / data | Concurrent commands can lose updates (no write lock) | Low-Med | S |
| S4 | Correctness | Index marked dirty *before* the write, so it can cache stale content | Low | S |
| S5 | Security | Some Windows reserved names not rejected | Low | S |
| S6 | Hardening | CSP allows the unused asset protocol | Low | S |
| S7 | Portability | Hard-coded Linux `O_NOFOLLOW` value on non-Windows | Low | S |
| E1 | Efficiency | Cold start about 1.1–1.6 s vs the 500 ms budget | Med | M |
| E2 | Efficiency | One huge paragraph full of `[[links]]` freezes the editor | Low | S |
| E3 | Efficiency | Inbox polled every 5 s even with no inbox set | Low | S |
| H1 | Hard-coded | Phase/OS/difficulty/log-kind lists defined in 4–5 places | Med | M |
| H2 | Hard-coded | IPC command list kept by hand in 5 places | Med | S |
| H3 | Hard-coded | Vault layout paths rebuilt as strings in the UI | Low | S |
| H4 | Hard-coded | Technique-note template inlined in `App.svelte` | Low | S |
| H5 | Hard-coded | `/etc/hosts` command hard-coded in the header | Low | S |
| H6 | Hard-coded | UI timings scattered as magic numbers | Low | S |
| H7 | Hard-coded | Difficulty colours duplicated and not themeable | Low | S |
| R1 | Refactor | `App.svelte` is 1,113 lines and owns everything | Med | L |
| R2 | Refactor | Copy-with-feedback logic copied into 4 components | Low | S |
| R3 | Refactor | Button and pill styles copied into 7 components | Low | S |
| R4 | Refactor | `api.ts` types hand-synced with Rust structs | Low | M |
| R5 | Refactor | `commands.rs` repeats `touch()` + `current()` | Low | S |

## Security

### S1: Search palette shows loot secrets unmasked (Med)

`Vault::md_files` returns every `.md` file, so `index.rs` puts the full text of `boxes/*/loot.md` into FTS. Ctrl+K then shows matching snippets: typing part of a password, or "pass", "flag" or "root", shows the secret in plain text. That gets around the masked loot view (M3), including when someone is watching your screen or you're recording. Backlink context lines from loot.md would show the same way.

**Fix:**
- Index loot.md by title only (empty body, no links); or
- keep it searchable but replace its snippet with "loot (masked)".

### S2: Export redaction gaps (Med)

`export::redact` removes loot values that are 4 or more characters long, plus 32-character hex runs. Writeups still leak:
- private keys (`-----BEGIN … PRIVATE KEY-----` blocks), which are common in notes
- crypt and ticket hashes such as `$6$…`, `$2y$…`, `$krb5tgs$…`, `$krb5asrep$…`, and NetNTLMv2 `user::DOMAIN:…`
- 40, 64 and 128-character hex (SHA1, SHA256, SHA512), and `0x`-prefixed 32-hex (the `x` blocks the boundary check)
- loot values shorter than 4 characters
- any password written in notes but never added to the loot table

**Fix:**
- Add pattern redactors for PEM blocks, `$id$` hashes, NetNTLM, and 40/64/128-hex.
- Redact short loot secrets when they appear as whole words.
- List the redacted *kinds* in the preview, and add a "possible secrets" warning for lines like `password[:=]`.

### S3: Lost updates between concurrent commands (Low-Med)

All commands are `async` and run concurrently. `update_box`, `append_timeline`, `save_loot`, `set_step_state`, `set_step_command`, `import_*` and editor autosave each read a note, change it and write it back, with no lock. Two overlapping writes to `box.md` or `timeline.md` keep only the last one: for example, autosave of box.md racing a phase click, or a timeline log racing an import. `mutate()` in the UI makes this unlikely but doesn't prevent it.

**Fix:** a vault-wide write `Mutex` taken by every mutating command (cheap, since writes are milliseconds). Combine with R5.

### S4: Index dirty flag set before the write (Low)

`state.touch()` runs *before* the write. A search or backlinks query between the two re-syncs, clears `dirty` and caches the old content until the next write or the 2 s resync. **Fix:** mark the index dirty after the write succeeds (keep it before as well if you like).

### S5: Missing Windows reserved names (Low)

`validate_component` doesn't reject `COM¹`–`COM³`, `LPT¹`–`LPT³` (superscript digits are device names on Windows) or `CONIN$`/`CONOUT$`. **Fix:** add them to the device check and the test.

### S6: CSP allows the unused asset protocol (Low)

`img-src` includes `asset: http://asset.localhost`, but the asset protocol isn't enabled or used. **Fix:** remove both from `csp` and `devCsp`.

### S7: `O_NOFOLLOW` hard-coded (Low)

`inbox.rs` uses `0o400000`, the Linux x86 value; macOS uses `0x100`. Only matters if the app is ported. **Fix:** use `libc::O_NOFOLLOW`, or gate the code to Linux.

### Verified as sound

These were checked with no changes needed:
- **Path rules:** checked per component with no link/junction traversal, plus a test.
- **Atomic writes:** a rename replaces a hardlink rather than writing through it.
- **Inbox:** reads use `FILE_FLAG_OPEN_REPARSE_POINT`, are re-checked on the open handle and snapshotted for import.
- **XML:** DOCTYPE refused, with depth and event caps.
- **FTS:** queries are quoted and parameterised.
- **Templating:** quotes untrusted values; trusted values are re-validated when read from hand-edited frontmatter.
- **References:** an allowlist, with writeups gated on retired.
- **Webview:** no `{@html}` or `innerHTML`; markdown links are never rendered as anchors.
- **IPC:** the isolation allowlist matches the capabilities, and the plugins have no JS permissions.
- **Clipboard:** sanitised.
- `style-src 'unsafe-inline'` remains, because CodeMirror and Svelte need it.

## Efficiency

Release build, vault of 950 notes and 50 boxes (median / p95, ms):

| Operation | Result | Budget |
|---|---|---|
| Box switch, end to end (4 IPC calls) | 17 / 26 | < 50 ✅ |
| Search, warm | 2.3 / 2.9 | < 50 ✅ |
| Search right after a write (index re-sync) | 14 / 21 | < 50 ✅ |
| Palette: open and type | 3.9 / 9.4 | ✅ |
| Typing in the editor (keystroke to frame) | 4.2 / 5.7 | < 16 ✅ |
| Typing in a 165k-line note with normal paragraphs | 4.1 / 6 | < 16 ✅ |
| `list_tree` | 11 / 31 | ✅ |
| `get_progress` | 22 | ✅ |
| `write_note` 20 KB (with fsync) | 15 / 19 | ✅ |
| **Cold start** to an interactive vault | **about 1.1–1.6 s** | < 500 ❌ |

### E1: Cold start misses the budget (Med)

Timeline of a fresh launch:
- Process start to page: about 0.5 s.
- Page loaded at about 80 ms.
- **The first IPC call (`open_last_vault`) doesn't start until 484–936 ms**, then takes 26–100 ms.

The gap is most likely the isolation iframe handshake: IPC waits until the isolation frame is ready. The window is blank (the splash) the whole time.

**Fix:**
- Confirm the cost with a throwaway build without isolation.
- Then render the app shell (sidebar and empty editor) immediately instead of the blank splash, so the app *looks* ready while the IPC waits. The boot screen already covers this when it's on.
- Keep isolation: it's a security layer.

### E2: One huge paragraph full of wikilinks (Low)

`@lezer/markdown`'s `LinkEnd` is roughly quadratic when a single paragraph has thousands of `[`. Measured with no blank lines:
- 8k lines: 363 ms per keystroke
- 20k lines: 2 s per keystroke
- 55k lines: the editor hung for minutes

The same size split into normal paragraphs is fine (4 ms). This happens in practice when a large unfenced tool output is pasted. QuickLog already fences pasted output.

**Fix:** above about 1 MB or 5k lines, turn off live preview, or switch the note to plain text with a banner.

### E3: Inbox poll with no inbox (Low)

`list_inbox` runs every 5 s and reads `config.json` from disk each time, even when no inbox is set. **Fix:** skip the poll when no inbox is configured, and cache the config in `AppState`.

### No action needed now

- Each note open makes 4 IPC calls (`read_note`, `get_box`, `get_guide`, `backlinks`), even within the same box. That's 17 ms in total; cache the box view only if this grows.
- The index re-sync walks the whole vault after a write, or after 2 s idle: about 10–14 ms at 950 notes. Add a file watcher if vaults reach 5k+ notes.
- Commands do blocking file I/O on the async runtime. That's fine at these durations; move to `spawn_blocking` if anything grows heavy.

## Hard-coded values that could be generic

- **H1:** The choice lists live in Rust enums (`boxes.rs`), `api.ts` types, `BoxForm` `<option>`s, the `BoxHeader` step and order arrays, and the `QuickLog` kinds. Adding a phase means editing five places.
  **Fix:** one `src/lib/schema.ts` with `as const` arrays (labels included) that the types and every UI list derive from, plus a Rust test that compares it with the enums.
- **H2:** IPC commands are listed in `main.rs`, `build.rs`, `capabilities/main.json`, `isolation/index.js` and `api.ts`. A missing entry fails at runtime only.
  **Fix:** a `cargo test` that parses the files and asserts the sets are equal.
- **H3:** The UI rebuilds paths: `` `boxes/${name}/box.md` `` in `App` and `ProgressView`, `'techniques'` in `followLink`, and `boxOf`. **Fix:** use the paths in `BoxView` and `BoxMeta`, and put the rest in one `paths.ts`.
- **H4:** The technique-note body is a string in `App.followLink`. **Fix:** a `templates/technique.md` seeded like the others, with the built-in text as a fallback.
- **H5:** The `/etc/hosts` command (`echo … | sudo tee -a /etc/hosts`) is in `BoxHeader`. This goes against the "commands are yours" approach. **Fix:** make it a profile variable (`HOSTS_CMD`) with the current text as the Parrot/Kali default.
- **H6:** Timings scattered across the UI: autosave 600, flash 2200, "copied" 1200 (×4), inbox poll 5000, palette debounce 120. **Fix:** a `timings.ts` file.
- **H7:** Difficulty colours are duplicated in `BoxHeader` and `ProgressView` and ignore themes. **Fix:** `--diff-easy` and similar variables in `app.css`.
- **Leave these hard-coded on purpose (security):** the reference allowlist, reserved variable names, the inbox extension allowlist, and the size caps.

## Refactoring

- **R1:** `App.svelte` (1,113 lines) holds vault, note, box, guide, loot, backlinks, inbox, dialogs, the palette and shortcuts. **Fix:** move state and logic into `.svelte.ts` controllers (`vault`, `box`, `guide`, `loot`), a `shortcuts.ts`, and a `Dialogs.svelte`. App becomes layout only. Do this last, after the other batches.
- **R2:** The `copied` state plus `setTimeout` is copied into `BoxHeader`, `ImportScan`, `LootPanel` and `PlaybookPanel`. **Fix:** a `createCopier()` helper in `clipboard.ts`.
- **R3:** `.btn`, `.primary` and pill styles are redefined in 7 components. **Fix:** shared classes in `app.css`.
- **R4:** `api.ts` mirrors the serde structs by hand. **Fix:** generate them (ts-rs or specta), or at minimum add a round-trip test per type.
- **R5:** Every mutating command repeats `state.touch(); state.current()?`. **Fix:** a `state.mutate(|vault| …)` helper that takes the write lock (S3) and marks the index dirty afterwards (S4).
- **Minor:**
  - A stale comment in `livePreview.ts` ("arrive in M3").
  - 37 pedantic clippy notes, all style: `format!` pushed onto a String, by-value arguments, `map().unwrap_or()`. Optional.

## Tooling

- `npm audit`: 2 low-severity advisories (`deepmerge`, used by `@sveltejs/vite-plugin-svelte` at build time only). Already known; no fix upstream yet.
- `cargo clippy -W clippy::pedantic`: style only, nothing correctness-related.
- `cargo audit` (cargo-audit 0.22.2, 1,422 RustSec advisories, 470 crates in Cargo.lock): **no vulnerabilities**. 5 warnings, none in the Windows build (`cargo tree -i <crate>` prints nothing for it). All come from Tauri's Linux-only parts and can only change with a Tauri update:
  - unmaintained `zbus_names`, `zvariant`, `zvariant_derive` (Linux D-Bus support in `tauri-plugin-opener`)
  - unmaintained `proc-macro-error` (build-time, via `glib-macros`)
  - unsound `glib` 0.18 (`VariantStrIter`; GTK stack via `tao`/`muda`)
- `cargo deny --target x86_64-pc-windows-msvc` (cargo-deny 0.20.2):
  - advisories, bans and sources: **ok**.
  - 5 crates appear in two versions (`getrandom`, `hashbrown`, `indexmap`, `miniz_oxide`, `syn`), all inside Tauri; they only cost build time.
- Licences in the Windows build: MIT, Apache-2.0, BSD-3-Clause, 0BSD, CC0-1.0, MIT-0, Unicode-3.0, Unlicense, Zlib and MPL-2.0.
  - MPL-2.0 covers `cssparser`, `cssparser-macros`, `selectors`, `dtoa-short` and `option-ext`, via Tauri. It's file-level copyleft: fine to use unmodified.
  - The only crate with no licence is this app itself (`htb-notepad` has no `license` field). That's the owner's call before publishing builds.
- Re-run with `cargo audit` and `cargo deny --target x86_64-pc-windows-msvc check advisories bans sources` in `src-tauri/`.

## Suggested fix batches

1. **Security:** S1, S2, S3 + S4 + R5, S5, S6, and a test for H2.
2. **Efficiency:** E1 (measure isolation cost, render the shell immediately), E3, E2 guard.
3. **Hard-coded values:** H1, H3, H4, H5, H6, H7.
4. **Refactoring:** R2, R3, R4, then R1.

Each batch: tests, clippy, svelte-check, a CDP smoke run, and one commit.
