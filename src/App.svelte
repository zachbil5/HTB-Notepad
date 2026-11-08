<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import { api, errorMessage, type Entry, type VaultInfo } from './lib/api';
  import FileTree from './lib/FileTree.svelte';
  import Editor, { type Note, type SaveStatus } from './lib/Editor.svelte';

  let vault = $state<VaultInfo | null>(null);
  let tree = $state<Entry[]>([]);
  let note = $state<Note | null>(null);
  let targetDir = $state('');
  let status = $state<SaveStatus>('saved');
  let error = $state<string | null>(null);
  let starting = $state(true);
  let creating = $state<'note' | 'folder' | null>(null);
  let newName = $state('');
  let nameInput = $state<HTMLInputElement>();
  let editor = $state<{ flush: () => Promise<void> }>();
  const expanded = new SvelteSet<string>();

  const parentOf = (p: string) => (p.includes('/') ? p.slice(0, p.lastIndexOf('/')) : '');
  const fail = (e: unknown) => (error = errorMessage(e));

  async function refresh() {
    tree = await api.listTree();
  }

  async function useVault(info: VaultInfo | null) {
    if (!info) return;
    vault = info;
    note = null;
    targetDir = '';
    expanded.clear();
    await refresh();
    if (info.scaffolded) await openNote('Welcome.md');
  }

  async function pickVault() {
    try {
      await editor?.flush();
      await useVault(await api.pickVault());
    } catch (e) {
      fail(e);
    }
  }

  async function openNote(path: string) {
    try {
      if (note?.path === path) return;
      await editor?.flush();
      const text = await api.readNote(path);
      note = { path, text };
      status = 'saved';
      targetDir = parentOf(path);
    } catch (e) {
      fail(e);
    }
  }

  function selectDir(path: string) {
    targetDir = path;
    if (expanded.has(path)) expanded.delete(path);
    else expanded.add(path);
  }

  async function startCreate(kind: 'note' | 'folder') {
    creating = kind;
    newName = '';
    await tick();
    nameInput?.focus();
  }

  async function submitCreate() {
    const kind = creating;
    const name = newName.trim();
    creating = null;
    if (!kind || !name) return;
    try {
      if (targetDir) expanded.add(targetDir);
      if (kind === 'note') {
        const path = await api.createNote(targetDir, name);
        await refresh();
        await openNote(path);
      } else {
        const path = await api.createFolder(targetDir, name);
        expanded.add(path);
        targetDir = path;
        await refresh();
      }
    } catch (e) {
      fail(e);
    }
  }

  async function save(path: string, text: string) {
    try {
      await api.writeNote(path, text);
    } catch (e) {
      fail(e);
      throw e;
    }
  }

  function onKeydown(e: KeyboardEvent) {
    if (!(e.ctrlKey || e.metaKey) || !vault) return;
    const k = e.key.toLowerCase();
    if (k === 'n') {
      e.preventDefault();
      void startCreate(e.shiftKey ? 'folder' : 'note');
    } else if (k === 'o') {
      e.preventDefault();
      void pickVault();
    }
  }

  onMount(() => {
    // Rust asks us to flush pending edits before the window closes.
    (window as unknown as { __htbFlushAndClose: () => Promise<void> }).__htbFlushAndClose = async () => {
      try {
        await editor?.flush();
      } finally {
        await api.closeWindow();
      }
    };
    const onHide = () => {
      if (document.visibilityState === 'hidden') void editor?.flush();
    };
    document.addEventListener('visibilitychange', onHide);

    api
      .openLastVault()
      .then(useVault)
      .catch(fail)
      .finally(() => (starting = false));

    return () => document.removeEventListener('visibilitychange', onHide);
  });

  const statusLabel: Record<SaveStatus, string> = {
    saved: 'Saved',
    unsaved: 'Unsaved',
    saving: 'Saving…',
    error: 'Save failed',
  };
</script>

<svelte:window onkeydown={onKeydown} />

{#if starting}
  <div class="splash"></div>
{:else if !vault}
  <main class="welcome">
    <h1><span class="accent">HTB</span> Notepad</h1>
    <p>Pick a folder to use as your vault. An empty folder gets the standard layout (boxes, techniques, playbooks…).</p>
    <button class="primary" onclick={pickVault}>Open vault folder</button>
    <p class="hint">Keep the vault outside cloud-sync folders and never share it with the attack VM.</p>
    {#if error}<p class="error">{error}</p>{/if}
  </main>
{:else}
  <div class="layout">
    <aside class="sidebar">
      <header>
        <button class="vault-name" title="Open another vault (Ctrl+O)" onclick={pickVault}>{vault.name}</button>
        <div class="actions">
          <button title="New note (Ctrl+N)" aria-label="New note" onclick={() => startCreate('note')}>＋</button>
          <button title="New folder (Ctrl+Shift+N)" aria-label="New folder" onclick={() => startCreate('folder')}>▣</button>
        </div>
      </header>

      {#if creating}
        <form
          class="create"
          onsubmit={(e) => {
            e.preventDefault();
            void submitCreate();
          }}
        >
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
        <FileTree
          entries={tree}
          {expanded}
          activePath={note?.path ?? null}
          {targetDir}
          onopen={openNote}
          onselectdir={selectDir}
        />
      </nav>
    </aside>

    <section class="main">
      {#if note}
        <div class="crumbs">{note.path.replace(/\.md$/i, '')}</div>
        <div class="editor-wrap">
          <Editor bind:this={editor} {note} {save} onstatus={(s) => (status = s)} />
        </div>
      {:else}
        <div class="empty">
          <p>Select a note, or press <kbd>Ctrl</kbd>+<kbd>N</kbd> to create one.</p>
        </div>
      {/if}
      <footer class="statusbar">
        {#if error}
          <button class="error" title="Dismiss" onclick={() => (error = null)}>⚠ {error}</button>
        {/if}
        <span class="spacer"></span>
        {#if note}<span class="status {status}">{statusLabel[status]}</span>{/if}
      </footer>
    </section>
  </div>
{/if}

<style>
  .splash {
    height: 100%;
    background: var(--bg);
  }
  .welcome {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 24px;
    text-align: center;
  }
  .welcome h1 {
    margin: 0 0 4px;
    font-size: 34px;
    letter-spacing: 0.5px;
  }
  .welcome p {
    max-width: 460px;
    margin: 0;
    color: var(--muted);
  }
  .accent {
    color: var(--accent);
  }
  .primary {
    margin-top: 8px;
    padding: 9px 18px;
    border: 1px solid var(--accent);
    border-radius: 6px;
    background: transparent;
    color: var(--accent);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .primary:hover {
    background: var(--accent);
    color: var(--bg);
  }
  .hint {
    font-size: 12.5px;
  }

  .layout {
    display: grid;
    grid-template-columns: 260px 1fr;
    height: 100%;
  }
  .sidebar {
    display: flex;
    flex-direction: column;
    min-width: 0;
    border-right: 1px solid var(--border);
    background: var(--panel);
  }
  .sidebar header {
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
  .actions button,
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

  .main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .crumbs {
    padding: 8px 16px;
    color: var(--muted);
    font-size: 12.5px;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .editor-wrap {
    flex: 1;
    min-height: 0;
  }
  .empty {
    flex: 1;
    display: grid;
    place-items: center;
    color: var(--muted);
  }
  kbd {
    padding: 1px 5px;
    border: 1px solid var(--border);
    border-radius: 3px;
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .statusbar {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 26px;
    padding: 0 12px;
    border-top: 1px solid var(--border);
    background: var(--panel);
    font-size: 12px;
  }
  .spacer {
    flex: 1;
  }
  .status {
    color: var(--muted);
  }
  .status.unsaved,
  .status.saving {
    color: var(--code);
  }
  .status.error,
  .error {
    color: var(--danger);
  }
  .statusbar .error {
    overflow: hidden;
    border: 0;
    background: none;
    font: inherit;
    white-space: nowrap;
    text-overflow: ellipsis;
    cursor: pointer;
  }
</style>
