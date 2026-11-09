<script lang="ts">
  import { tick } from 'svelte';
  import type { SvelteSet } from 'svelte/reactivity';
  import type { Entry } from '$lib/api';
  import FileTree from './FileTree.svelte';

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
    onprogress: () => void;
    onsettings: () => void;
    oncreate: (kind: 'note' | 'folder', name: string) => void;
    onopen: (path: string) => void;
    onselectdir: (path: string, isBox: boolean) => void;
  }

  let {
    vaultName,
    tree,
    expanded,
    activePath,
    targetDir = $bindable(),
    onpickvault,
    onnewbox,
    onprogress,
    onsettings,
    oncreate,
    onopen,
    onselectdir,
  }: Props = $props();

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
      <button class="icon-btn" title="Progress & techniques" onclick={onprogress}>▤</button>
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
      <button class="root" class:target={targetDir === ''} onclick={() => (targetDir = '')}>/</button>
      <FileTree entries={tree} {expanded} {activePath} {targetDir} {onopen} {onselectdir} />
    </nav>
  {/if}
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    min-width: 0;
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
    overflow: auto;
    padding: 0 6px 12px;
  }
  .root {
    width: 100%;
    padding: 3px 8px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    text-align: left;
    cursor: pointer;
  }
  .root:hover {
    background: var(--hover);
  }
  .root.target {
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
