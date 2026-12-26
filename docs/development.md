# Development

Commands, code rules and tests. [AGENTS.md](../AGENTS.md) has the short version: the checks to run and how to try a change in the real app.

## Commands

Requirements: Node 24+, Rust stable (MSVC), and WebView2, which ships with Windows 11.

| Task | Command |
|---|---|
| Install dependencies | `npm ci` |
| Run with hot reload | `npm run tauri dev` |
| Type-check the frontend | `npm run check` |
| Rust tests and lints | `cargo test` / `cargo clippy --all-targets` (in `src-tauri/`) |
| Lint the frontend, including its import layers | `npm run lint` |
| Frontend security, docs and Rust layer tests | `npm test` |
| Format the Rust code | `cargo fmt` (in `src-tauri/`; for the fuzz targets add `--manifest-path fuzz/Cargo.toml`) |
| Rust dependency policy | `cargo deny check` (in `src-tauri/`; install with `cargo install cargo-deny`) |
| Fuzz a parser | `cargo +nightly fuzz run scan` (in `src-tauri/`; targets: `scan`, `frontmatter`, `loot`, `fences`, `playbook`, `redact`, `evidence`) |
| Release build and installer | `npm run tauri build` |

## Toolchain and conventions

- The Rust crate is a library (`src/lib.rs`, with `run()`) plus a thin `main.rs`, the standard Tauri v2 layout. The fuzz targets and tests link against the library.
- Fuzzing needs nightly Rust and `cargo install cargo-fuzz`. On Windows, add the MSVC AddressSanitizer runtime folder (`...\VC\Tools\MSVC\<version>\bin\Hostx64\x64`) to `PATH`, or run it in CI on Linux.
- `git blame` can skip commits that only reformat: run `git config blame.ignoreRevsFile .git-blame-ignore-revs` once. Add a commit to that file only if it changes nothing but layout.
- TypeScript is pinned to 6.x because `svelte-check` doesn't support TypeScript 7 yet.
- The frontend's choice lists (phases, OS, difficulty, profiles, log kinds) live in `src/lib/core/schema.ts`, vault paths in `core/paths.ts`, and UI timings in `core/timings.ts`. The `schema_matches_frontend` test fails if schema.ts or paths.ts drift from the Rust enums and constants.
- Difficulty colours are theme tokens (`--diff-easy` and so on in `app.css`).
- Shared button classes (`.primary`, `.secondary`, `.ghost`) and shared basics (`.muted`, `.error`, `code`, `kbd`, `textarea`, `.dialog-footer`) live in `app.css`. Components add only their own tweaks.
- When one component's parts share styles (for example the loot sections), the parent keeps them, scoped with `.parent :global(...)`, so the parts don't copy them.

## Layers

Dependencies point one way: lower layers never import higher ones.

- **Rust:** pure core (parsing, validation, rendering; no file access) → vault storage → features (boxes, playbooks, scans, loot, export) → `commands/` (the IPC layer). Features may use each other, but not in a circle. `tests/layers.test.mjs` enforces this and lists the few known exceptions; remove one when you fix it, and don't add more.
- **UI**, in `src/lib/`, imported as `$lib/...` across folders and `./...` within one. `eslint.config.js` enforces this table:

| Folder | Holds | May import |
|---|---|---|
| `api/` | `types.ts` (mirrors the Rust structs), `commands.ts` (typed calls), `errors.ts` | `core/` |
| `core/` | `schema.ts`, `paths.ts`, `timings.ts`: constants shared with Rust | nothing |
| `util/` | `clipboard.ts`, `copier.svelte.ts`, `tree.ts` | `api/`, `core/` |
| `state/` | the state classes, plus `storage.ts` (per-computer UI flags) | `api/`, `core/`, `util/` |
| `components/` | `app/` (sidebar, status bar, palette, `summary/`, shortcuts), `box/` (header, forms, playbook, `loot/`, `import/`), `editor/` (CodeMirror setup), `fx/` (effects and their settings), `common/` (`Modal`, `ConfirmDelete`, `Icon`) | everything above |

- `App.svelte` sits on top and lays the window out.
- Types that state classes need (`Dialog`, `Note`, `SaveStatus`, `BoxFormValues`) are defined in `state/`, so state never imports from components.
- App state lives in `src/lib/state/` as classes with `$state` fields:
  - `ui`: dialogs, status messages, side panel
  - `workspace`: vault, tree, open note, saving, following links
  - `box`, `guide`, `lessons`, `drill`, `loot`, `backlinks`, `inbox`: one class each
- Each state class owns the `$effect`s that reload it when what it depends on changes. Classes hear about editor saves through `workspace.onSaved`. They're created in `App.svelte`, which ties those effects to its lifetime.
- `App.svelte` is layout and wiring only: it creates the state objects and connects the few flows that span several of them (shortcuts, palette, "found" opening the quick log).
- The effects layer is `components/fx/Effects.svelte`.
- Copy buttons use `createCopier()` from `util/copier.svelte.ts`.

## Contract tests

Run by `cargo test`; each fails when the two sides drift apart:

- `command_lists_agree`: the five IPC command lists.
- `schema_matches_frontend`: `core/schema.ts` and `core/paths.ts`.
- `api_types_match_rust_json`: every response type's JSON fields equal its interface in `api/types.ts`, built from real calls on a temporary vault.

## Code rules

The aim is a repo you can read one file at a time: each file has one clear job, every rule lives in one place, and the UI follows the conventions Svelte 5 is built around.

### One job per file

- A file's name says what it does, and it opens with a one-line comment stating its purpose and what it doesn't own.
- A file over about 300 lines of code (tests not counted) is a sign it does more than one job: split it.

### One home for every rule

- Each piece of logic lives in exactly one module, and everything else imports it.
- Copy-paste is allowed once: the second time something is needed, it moves into a shared module.
- Rules shared between Rust and the UI (choice lists, paths, IPC commands, response types) are kept in step by contract tests ([above](#contract-tests)), not by care.

### Group by feature

When a feature grows past one file it becomes a folder of focused files (for example `boxes/model.rs`, `boxes/store.rs`, `boxes/timeline.rs`; `components/box/…`), not a folder of "all the parsers" or "all the helpers". In Rust, `x.rs` is a short facade: module docs, the list of parts and the public API it re-exports. Helpers internal to a feature are `pub(super)`.

### Thin edges

- IPC commands only check input, call one feature function and convert errors. Business logic never lives in a command.
- Components only show state and report what the user did through callback props. The work happens in state modules and in Rust.

### Svelte 5 conventions

- Runes only: `$state`, `$derived`, `$props`, `$bindable`. No stores or `createEventDispatcher` in new code.
- `$derived` for anything computed. `$effect` only to sync with the outside world (loading from Rust, timers, DOM APIs), with `untrack` where a dependency must not re-trigger it.
- Shared state lives in `.svelte.ts` modules (classes with `$state` fields) instead of being passed down through layers of props.
- Components take props in and report out through callback props (`onsave`, `onopen`). Composition uses snippets.
- Styling:
  - colours and sizes are variables in `app.css`, so themes work everywhere
  - shared classes (buttons, badges, form rows) live in `app.css`
  - components keep only the scoped styles that are theirs

### Tests

- Tests sit next to the code they test (`#[cfg(test)] mod tests`), moving to a sibling `tests.rs` when long.
- Pure core functions are tested without a vault; features are tested on a temporary vault.
- Boundaries between Rust and the UI have contract tests.

### Comments

Comments explain why, not what. Security-relevant choices name the doc section that motivates them, for example `docs/security.md#parsing`. `npm test` checks that every such reference resolves.
