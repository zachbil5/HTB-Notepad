<script lang="ts">
  import type { MainView } from '$lib/state/ui.svelte';
  import { tick } from 'svelte';
  import type { SvelteSet } from 'svelte/reactivity';
  import type { Entry } from '$lib/api';
  import FileTree, { type EntryAction } from './FileTree.svelte';
  import Icon from '$lib/components/common/Icon.svelte';
  import { splitTree, type Section } from './sections';

  interface Props {
    /** Null while the vault is still opening: a skeleton is drawn instead. */
    vaultName: string | null;
    tree: Entry[];
    expanded: SvelteSet<string>;
    activePath: string | null;
    /** Folder new notes and folders go into ("" = vault root). */
    targetDir: string;
    onpickvault: () => void;
    onnewbox: () => void;
    /** What the main pane shows (the Summary or Drill row is highlighted). */
    view: MainView;
    onsummary: () => void;
    ondrill: () => void;
    /** Reviewed drill cards due now (a badge on the Drill row). */
    drillDue: number;
    onsettings: () => void;
    oncreate: (kind: 'note' | 'folder', name: string) => void;
    onopen: (path: string) => void;
    onselectdir: (path: string, isBox: boolean) => void;
    /** A row's hover icon (properties, delete). */
    onaction: (action: EntryAction, entry: Entry) => void;
  }

  let {
    vaultName,
    tree,
    expanded,
    activePath,
    targetDir = $bindable(),
    onpickvault,
    onnewbox,
    view,
    onsummary,
    ondrill,
    drillDue,
    onsettings,
    oncreate,
    onopen,
    onselectdir,
    onaction,
  }: Props = $props();

  // The vault layout is pinned on top in a fixed order; the rest follows.
  const split = $derived(splitTree(tree));
  const count = (e: Entry) => (e.kind === 'dir' ? e.children.length : 0);

  let creating = $state<'note' | 'folder' | null>(null);
  let newName = $state('');
  let nameInput = $state<HTMLInputElement>();

  /** Show the inline name field for a new note or folder (Ctrl+N / Ctrl+Shift+N). */
  export async function startCreate(kind: 'note' | 'folder') {
    creating = kind;
    newName = '';
    await tick();
    nameInput?.focus();
  }

  function submit(e: SubmitEvent) {
    e.preventDefault();
    const kind = creating;
    const name = newName.trim();
    creating = null;
    if (kind && name) oncreate(kind, name);
  }
</script>

<aside class="sidebar" aria-busy={vaultName === null}>
  {#if vaultName === null}
    <!-- Drawn at once while the vault opens (the first IPC call waits for the
         isolation handshake), so start-up shows the app instead of a blank window. -->
    <header><span class="skeleton name"></span></header>
    <div class="side-actions"><span class="skeleton bar"></span></div>
    <div class="tree">
      {#each [70, 55, 62, 48, 58] as w, i (i)}<span class="skeleton row" style:width="{w}%"></span>{/each}
    </div>
  {:else}
    <header>
      <button class="vault-name" title="Open another vault (Ctrl+O)" onclick={onpickvault}>{vaultName}</button>
      <div class="actions">
        <button title="New note (Ctrl+N)" aria-label="New note" onclick={() => startCreate('note')}>＋</button>
        <button title="New folder (Ctrl+Shift+N)" aria-label="New folder" onclick={() => startCreate('folder')}>▣</button>
      </div>
    </header>

    <div class="side-actions">
      <button class="new-box" title="New box (Ctrl+Shift+B)" onclick={onnewbox}>◆ New box</button>
      <button class="icon-btn" title="Theme & effects (Ctrl+,)" aria-label="Settings" onclick={onsettings}>⚙</button>
    </div>

    {#if creating}
      <form class="create" onsubmit={submit}>
        <input
          bind:this={nameInput}
          bind:value={newName}
          placeholder={creating === 'note' ? 'Note name' : 'Folder name'}
          spellcheck="false"
          maxlength="200"
          onkeydown={(e) => e.key === 'Escape' && (creating = null)}
          onblur={() => (creating = null)}
        />
        <small>in /{targetDir}</small>
      </form>
    {/if}

    <nav class="tree">
      {#snippet section(s: Section)}
        {@const e = s.entry}
        <div class="section">
          {#if e.kind === 'dir'}
            <button
              class="section-row"
              class:target={targetDir === e.path}
              title={targetDir === e.path ? 'Selected: new notes and folders go here' : undefined}
              aria-expanded={expanded.has(e.path)}
              onclick={() => onselectdir(e.path, false)}
            >
              <Icon name={s.icon} />
              <span class="section-name">{s.label}</span>
              <span class="count">{count(e)}</span>
              <span class="chev" class:open={expanded.has(e.path)}>▸</span>
            </button>
            {#if expanded.has(e.path)}
              <div class="children">
                <FileTree entries={e.children} depth={1} {expanded} {activePath} {targetDir} {onopen} {onselectdir} {onaction} />
              </div>
            {/if}
          {:else}
            <button class="section-row" class:active={activePath === e.path} onclick={() => onopen(e.path)}>
              <Icon name={s.icon} />
              <span class="section-name">{s.label}</span>
            </button>
          {/if}
        </div>
      {/snippet}

      {#each split.top as s (s.entry.path)}{@render section(s)}{/each}
      <div class="section">
        <button class="section-row" class:active={view === 'summary'} onclick={onsummary}>
          <Icon name="chart" />
          <span class="section-name">Summary</span>
        </button>
        <button class="section-row" class:active={view === 'drill'} onclick={ondrill}>
          <Icon name="cards" />
          <span class="section-name">Drill</span>
          {#if drillDue}<span class="count due" title="{drillDue} {drillDue === 1 ? 'card' : 'cards'} due">{drillDue}</span>{/if}
        </button>
      </div>
      {#each split.sections as s (s.entry.path)}{@render section(s)}{/each}

      <div class="divider">
        <button class="root" class:target={targetDir === ''} title="New notes and folders go in the vault root" onclick={() => (targetDir = '')}>
          Your notes
        </button>
      </div>
      {#if split.rest.length}
        <FileTree entries={split.rest} {expanded} {activePath} {targetDir} {onopen} {onselectdir} {onaction} />
      {:else}
        <p class="empty">Ctrl+N for a note, Ctrl+Shift+N for a folder.</p>
      {/if}
    </nav>
  {/if}
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    border-right: 1px solid var(--border);
    background: var(--panel);
  }
  header {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 10px 8px 6px 12px;
  }
  .vault-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    padding: 4px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--fg-strong);
    font: inherit;
    font-weight: 600;
    text-align: left;
    white-space: nowrap;
    text-overflow: ellipsis;
    cursor: pointer;
  }
  .vault-name:hover {
    background: var(--hover);
  }
  .actions {
    display: flex;
    gap: 2px;
  }
  .actions button {
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    font-size: 15px;
    cursor: pointer;
  }
  .actions button:hover {
    background: var(--hover);
    color: var(--accent);
  }
  .side-actions {
    display: flex;
    gap: 6px;
    margin: 2px 10px 10px;
  }
  .new-box {
    flex: 1;
    padding: 6px 10px;
    border: 1px dashed var(--accent-dim);
    border-radius: 6px;
    background: none;
    color: var(--accent);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  .new-box:hover {
    border-style: solid;
    background: var(--active);
  }
  .icon-btn {
    width: 34px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .icon-btn:hover {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .create {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0 10px 8px;
  }
  .create input {
    padding: 6px 8px;
    border: 1px solid var(--accent-dim);
    border-radius: 4px;
    outline: none;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 13.5px;
  }
  .create small {
    color: var(--muted);
    font-size: 11.5px;
  }
  .tree {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 4px 8px 12px;
  }
  /* Each section is its own bordered group, so it's clear where one
     ends and the next begins. */
  .section {
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 6px;
  }
  .section + .section {
    margin-top: 6px;
  }
  .section-row + .section-row {
    border-top: 1px solid var(--border);
  }
  .children {
    padding: 2px 0 4px;
    border-top: 1px solid var(--border);
  }
  .section-row {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 5px 8px;
    border: 0;
    border-left: 2px solid transparent;
    border-radius: 0;
    background: none;
    color: var(--fg-strong);
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  .section-row :global(svg) {
    color: var(--accent);
  }
  .section-row:hover {
    background: var(--hover);
  }
  .section-row:focus-visible {
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }
  /* Same two greens as the tree rows: open = filled, bright edge;
     selected folder = darker edge only. */
  .section-row.active {
    border-left-color: var(--accent);
    background: var(--active);
  }
  .section-row.target {
    border-left-color: var(--accent-dim);
  }
  .section-name {
    flex: 1;
    min-width: 0;
  }
  .count.due {
    background: var(--accent);
    color: var(--bg);
    font-weight: 700;
  }
  .count {
    min-width: 18px;
    padding: 0 5px;
    border-radius: 8px;
    background: var(--hover);
    color: var(--muted);
    font-size: 11px;
    font-weight: 500;
    text-align: center;
  }
  .chev {
    width: 10px;
    color: var(--muted);
    font-size: 10px;
    transition: transform 80ms ease-out;
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .divider {
    margin: 10px 0 4px;
    padding-top: 8px;
    border-top: 1px solid var(--border);
  }
  .root {
    width: 100%;
    padding: 3px 8px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
    text-align: left;
    cursor: pointer;
  }
  .empty {
    margin: 4px 8px;
    color: var(--muted);
    font-size: 12px;
  }
  .root:hover {
    background: var(--hover);
  }
  .root.target {
    box-shadow: inset 2px 0 0 var(--accent-dim);
    color: var(--accent);
  }
  .skeleton {
    display: block;
    height: 12px;
    border-radius: 4px;
    background: var(--hover);
  }
  .skeleton.name {
    width: 45%;
    height: 14px;
    margin: 7px 4px;
  }
  .skeleton.bar {
    flex: 1;
    height: 30px;
    border-radius: 6px;
  }
  .skeleton.row {
    margin: 10px 8px;
  }
</style>
