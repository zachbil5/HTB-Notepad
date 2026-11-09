<script lang="ts">
  // Import nmap output into a box: paste it, or pick a file from the VM
  // shared-folder inbox. Always previewed first; the import uses exactly
  // what was previewed.
  import { onMount } from 'svelte';
  import { api, errorMessage, type ImportResult, type InboxStatus, type ScanPreview } from '$lib/api';
  import InboxFiles from '$lib/components/box/import/InboxFiles.svelte';
  import InboxSetup from '$lib/components/box/import/InboxSetup.svelte';
  import ScanPreviewTable from '$lib/components/box/import/ScanPreviewTable.svelte';

  interface Props {
    boxName: string;
    boxIp: string | null;
    /** Called after a successful import. */
    onimported: (r: ImportResult) => void;
    oncancel: () => void;
  }

  let { boxName, boxIp, onimported, oncancel }: Props = $props();

  let tab = $state<'paste' | 'inbox'>('paste');
  let text = $state('');
  let preview = $state<ScanPreview | null>(null);
  let source = $state<{ kind: 'paste' } | { kind: 'inbox'; file: string } | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let inbox = $state<InboxStatus | null>(null);
  let textarea = $state<HTMLTextAreaElement>();

  const waiting = $derived(inbox?.files.filter((f) => !f.rejected).length ?? 0);

  onMount(() => {
    textarea?.focus();
    void refreshInbox();
  });

  /** Run a call, showing its error in the dialog instead of throwing. */
  async function attempt(fn: () => Promise<void>) {
    error = null;
    try {
      await fn();
    } catch (e) {
      error = errorMessage(e);
    }
  }

  const refreshInbox = () => attempt(async () => void (inbox = await api.listInbox()));

  const chooseInbox = () =>
    attempt(async () => {
      const s = await api.pickInbox();
      if (s) inbox = s;
    });

  const previewPaste = () =>
    attempt(async () => {
      preview = null;
      if (!text.trim()) return;
      preview = await api.previewScan(text);
      source = { kind: 'paste' };
    });

  const previewFile = (file: string) =>
    attempt(async () => {
      preview = null;
      preview = await api.previewInbox(file);
      source = { kind: 'inbox', file };
    });

  async function doImport() {
    if (!source || busy) return;
    const from = source;
    busy = true;
    await attempt(async () => {
      onimported(from.kind === 'paste' ? await api.importScan(boxName, text) : await api.importInbox(boxName, from.file));
    });
    busy = false;
  }
</script>

<div class="import">
  <nav class="tabs">
    <button class:active={tab === 'paste'} onclick={() => (tab = 'paste')}>Paste output</button>
    <button class:active={tab === 'inbox'} onclick={() => (tab = 'inbox')}>
      Inbox{#if waiting}<span class="count">{waiting}</span>{/if}
    </button>
  </nav>

  {#if tab === 'paste'}
    <p class="hint">Paste nmap output: normal (<code>-oN</code>), grepable (<code>-oG</code>) or XML (<code>-oX</code>).</p>
    <textarea
      bind:this={textarea}
      bind:value={text}
      rows="9"
      spellcheck="false"
      placeholder="Nmap scan report for {boxIp ?? '10.10.10.x'}&#10;PORT   STATE SERVICE VERSION&#10;22/tcp open  ssh     OpenSSH ..."
      oninput={() => (preview = null)}
    ></textarea>
    {#if !preview}
      <div class="row"><button class="secondary" disabled={!text.trim()} onclick={previewPaste}>Preview</button></div>
    {/if}
  {:else if !inbox?.path}
    <InboxSetup onchoose={chooseInbox} />
  {:else}
    <InboxFiles
      inbox={{ ...inbox, path: inbox.path }}
      selected={source?.kind === 'inbox' ? source.file : null}
      onpick={previewFile}
      onrefresh={refreshInbox}
      onchoose={chooseInbox}
    />
  {/if}

  {#if preview}<ScanPreviewTable {preview} {boxIp} />{/if}

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <footer class="dialog-footer">
    <button class="ghost" onclick={oncancel}>Cancel</button>
    <button class="primary" disabled={!preview || busy} onclick={doImport}>Import into {boxName}</button>
  </footer>
</div>

<style>
  .import {
    padding: 4px 20px 16px;
  }
  .tabs {
    display: flex;
    gap: 2px;
    margin-bottom: 10px;
    border-bottom: 1px solid var(--border);
  }
  .tabs button {
    padding: 6px 12px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .tabs button.active {
    border-bottom-color: var(--accent);
    color: var(--fg-strong);
  }
  .count {
    margin-left: 6px;
    padding: 0 6px;
    border-radius: 999px;
    background: var(--accent);
    color: var(--bg);
    font-size: 11px;
    font-weight: 700;
  }
  textarea {
    padding: 10px;
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .row {
    margin-top: 8px;
  }
  .error {
    margin: 10px 0 0;
    font-size: 13px;
  }

  /* Shared with the inbox parts inside this dialog. */
  .import :global(.hint) {
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }
  .import :global(code) {
    font-size: 12px;
  }
  .import :global(.secondary) {
    padding: 6px 12px;
    font-size: 13px;
  }
</style>
