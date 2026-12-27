# Feature map

From a feature to the files behind it. Paths are relative to the folder in each column's heading; a Rust module `x.rs` often has a folder `x/` beside it, listed in its header.

`npm test` checks this map: every path must exist, and every command file, state file, component and top-level Rust module must be listed. When it fails, fix the row rather than the test.

## Features

| Feature | Behaviour in `docs/` | Components in `src/lib/components/` | State in `src/lib/state/` | Commands in `src-tauri/src/commands/` | Rust in `src-tauri/src/` |
|---|---|---|---|---|---|
| Boxes: create, edit, phases, timeline | [box.md](../DESIGN.md#boxmd-frontmatter), [view](features.md#box-view) | `box/BoxForm.svelte`, `box/BoxHeader.svelte`, `box/BoxChips.svelte`, `box/PhaseStepper.svelte`, `box/BoxTabs.svelte`, `box/SideTabs.svelte`, `box/QuickLog.svelte` | `box.svelte.ts` | `boxes.rs` | `boxes.rs` |
| Playbook guide and hints | [playbooks](features.md#playbooks), [hints](features.md#hint-ladder) | `box/PlaybookPanel.svelte`, `box/PlaybookStep.svelte` | `guide.svelte.ts` | `guide.rs` | `playbook.rs`, `template.rs`, `references.rs` |
| Coverage ("Not tried") | [coverage](features.md#coverage-panel) | `box/CoveragePanel.svelte` | `guide.svelte.ts` | `guide.rs` | `playbook/coverage.rs` |
| Scan import and services | [scan import](features.md#scan-import), [by hand](features.md#adding-a-service-by-hand) | `box/ImportScan.svelte`, `box/import/`, `box/AddService.svelte` | `box.svelte.ts` | `scan.rs` | `scan.rs`, `services.rs`, `boxes/services.rs` |
| Tool output as evidence | [evidence](features.md#tool-output-as-evidence) | `box/ImportScan.svelte`, `box/import/EvidencePreview.svelte` | `box.svelte.ts` | `evidence.rs` | `evidence.rs` |
| VM shared-folder inbox | [inbox](security.md#shared-folder-inbox) | `box/import/InboxSetup.svelte`, `box/import/InboxFiles.svelte` | `inbox.svelte.ts` | `scan.rs`, `evidence.rs` | `inbox.rs`, `config.rs` |
| Loot | [loot](features.md#loot) | `box/LootPanel.svelte`, `box/loot/` | `loot.svelte.ts` | `loot.rs` | `loot.rs` |
| Findings | [findings](features.md#findings) | `box/Findings.svelte` | `ui.svelte.ts` | `findings.rs` | `findings.rs` |
| Retrospective and lessons | [retrospective](features.md#retrospective), [lessons](features.md#lessons-into-playbooks) | `box/RetroLessons.svelte` | `lessons.svelte.ts` | `guide.rs` | `boxes/retro.rs`, `playbook/promote.rs` |
| Drill | [drills](features.md#recall-drills) | `app/drill/` | `drill.svelte.ts` | `drills.rs` | `drills.rs` |
| Summary and independence | [summary](features.md#summary), [independence](features.md#independence-metric) | `app/summary/` | | `summary.rs` | `summary.rs`, `usage.rs` |
| Box info ("at a glance") | [sidebar](features.md#sidebar) | `box/BoxInfo.svelte` | | `summary.rs` | `usage.rs` |
| Writeup export | [export](features.md#writeup-export) | `box/ExportDialog.svelte` | | `export.rs` | `export.rs` |
| Search, wikilinks, backlinks | [search](features.md#search-and-links) | `app/Palette.svelte`, `app/palette.ts`, `app/Backlinks.svelte`, `editor/links.ts` | `backlinks.svelte.ts`, `workspace.svelte.ts` | `search.rs` | `index.rs` |
| Notes and the editor | [editor limits](../DESIGN.md#performance-budgets) | `editor/` | `workspace.svelte.ts` | `vault.rs` | `vault.rs` |
| Sidebar tree and deleting | [sidebar](features.md#sidebar), [deleting](features.md#deleting) | `app/Sidebar.svelte`, `app/FileTree.svelte`, `app/sections.ts`, `common/ConfirmDelete.svelte` | `workspace.svelte.ts` | `vault.rs` | `entries.rs`, `vault/tree.rs`, `vault/trash.rs` |
| First run and getting started | [getting started](features.md#getting-started) | `app/Welcome.svelte`, `app/GettingStarted.svelte` | `workspace.svelte.ts` | `vault.rs`, `guide.rs` | `starter.rs`, `getting_started.rs` |
| Keyboard shortcuts | [shortcuts](features.md#keyboard-shortcuts) | `app/ShortcutSheet.svelte`, `app/shortcuts.ts` | | | |
| Effects, themes, settings | [effects](features.md#effects-and-themes) | `fx/` | | | |

Playbooks, profiles and templates that ship with the app are in `src-tauri/resources/`.

## Shared by every feature

| What | Files |
|---|---|
| Wiring and layout | `src/App.svelte`, `src/lib/components/app/StatusBar.svelte` |
| Dialogs, status messages, per-computer UI flags | `src/lib/state/ui.svelte.ts`, `src/lib/state/storage.ts` |
| Dialog, menu and icon components | `src/lib/components/common/` |
| Typed calls to Rust | `src/lib/api/` |
| Constants shared with Rust | `src/lib/core/` |
| Open vault, index handle and write lock | `src-tauri/src/commands/state.rs` |
| App setup and the command list | `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`, `src-tauri/src/commands.rs` |
| Reading and editing Markdown | `src-tauri/src/frontmatter.rs`, `src-tauri/src/markdown.rs`, `src-tauri/src/lines.rs` |
| Validating and cleaning untrusted text | `src-tauri/src/validate.rs`, `src-tauri/src/text.rs` |
| Time, errors, start-up timings | `src-tauri/src/clock.rs`, `src-tauri/src/error.rs`, `src-tauri/src/startup.rs` |
| IPC and webview security | `isolation/index.js`, `src-tauri/capabilities/main.json`, `src-tauri/tauri.conf.json`, `src-tauri/src/ipc_surface_tests.rs` |
