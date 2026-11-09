<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorMessage, type ImportResult, type InboxStatus, type ScanPreview } from '../api';
  import { copyText } from '../clipboard';
  import { COPIED_MS } from '../timings';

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

  const total = $derived(preview?.hosts.reduce((n, h) => n + h.services.length, 0) ?? 0);

  onMount(() => {
    textarea?.focus();
    void refreshInbox();
  });

  async function refreshInbox() {
    try {
      inbox = await api.listInbox();
    } catch (e) {
      error = errorMessage(e);
    }
  }

  async function previewPaste() {
    error = null;
    preview = null;
    if (!text.trim()) return;
    try {
      preview = await api.previewScan(text);
      source = { kind: 'paste' };
    } catch (e) {
      error = errorMessage(e);
    }
  }

  async function previewFile(file: string) {
    error = null;
    preview = null;
    try {
      preview = await api.previewInbox(file);
      source = { kind: 'inbox', file };
    } catch (e) {
      error = errorMessage(e);
    }
  }

  async function chooseInbox() {
    try {
      const s = await api.pickInbox();
      if (s) inbox = s;
    } catch (e) {
      error = errorMessage(e);
    }
  }

  async function doImport() {
    if (!source || busy) return;
    busy = true;
    error = null;
    try {
      const r =
        source.kind === 'paste' ? await api.importScan(boxName, text) : await api.importInbox(boxName, source.file);
      onimported(r);
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }

  const fmtSize = (n: number) => (n < 1024 ? `${n} B` : n < 1048576 ? `${(n / 1024).toFixed(1)} KB` : `${(n / 1048576).toFixed(1)} MB`);

  const mountVbox =
    'sudo mkdir -p /mnt/htb-inbox && sudo mount -t vboxsf -o noexec,nosuid,nodev,uid=$(id -u),gid=$(id -g) htb-inbox /mnt/htb-inbox';
  const mountVmware =
    'sudo mkdir -p /mnt/htb-inbox && sudo vmhgfs-fuse .host:/htb-inbox /mnt/htb-inbox -o noexec,nosuid,nodev,allow_other';
  let copied = $state<string | null>(null);
  async function copy(id: string, t: string) {
    if (await copyText(t)) {
      copied = id;
      setTimeout(() => copied === id && (copied = null), COPIED_MS);
    }
  }
</script>

<div class="import">
  <nav class="tabs">
    <button class:active={tab === 'paste'} onclick={() => (tab = 'paste')}>Paste output</button>
    <button class:active={tab === 'inbox'} onclick={() => (tab = 'inbox')}>
      Inbox{#if inbox?.files.length}<span class="count">{inbox.files.filter((f) => !f.rejected).length}</span>{/if}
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
    <div class="setup">
      <p>
        The inbox is a <b>dedicated, empty folder</b> shared with your Parrot/Kali VM. Save scan output there (e.g.
        <code>-oX /mnt/htb-inbox/scan.xml</code>) and import it here. Never share your vault or a whole drive.
      </p>
      <ol>
        <li>Create a folder such as <code>E:\HTB-Inbox</code> and share only that folder with the VM, named <code>htb-inbox</code>. Turn off drag-and-drop.</li>
        <li>
          Mount it in the VM without execute permissions:
          <button class="cmd" onclick={() => copy('vbox', mountVbox)}>{copied === 'vbox' ? 'copied' : 'VirtualBox command'}</button>
          <button class="cmd" onclick={() => copy('vmw', mountVmware)}>{copied === 'vmw' ? 'copied' : 'VMware command'}</button>
        </li>
        <li>Choose the same folder here:</li>
      </ol>
      <button class="secondary" onclick={chooseInbox}>Choose inbox folder…</button>
    </div>
  {:else}
    <div class="inbox-head">
      <span class="path" title={inbox.path}>{inbox.path}</span>
      <button class="link" onclick={refreshInbox}>Refresh</button>
      <button class="link" onclick={chooseInbox}>Change…</button>
    </div>
    {#if inbox.error}
      <p class="error">{inbox.error}</p>
    {:else if inbox.files.length === 0}
      <p class="hint">Empty. Save nmap output into the shared folder from your VM.</p>
    {:else}
      <ul class="files">
        {#each inbox.files as f (f.name)}
          <li>
            <button
              class="file"
              class:selected={source?.kind === 'inbox' && source.file === f.name}
              disabled={!!f.rejected}
              title={f.rejected ?? 'Preview'}
              onclick={() => previewFile(f.name)}
            >
              <span class="name">{f.name}</span>
              <span class="meta">{f.rejected ?? fmtSize(f.size)}</span>
            </button>
          </li>
        {/each}
      </ul>
      <p class="hint">Files are imported once and then deleted from the inbox.</p>
    {/if}
  {/if}

  {#if preview}
    <section class="preview">
      <h3>{total} open port{total === 1 ? '' : 's'} · {preview.format} format</h3>
      {#each preview.hosts as h, i (i)}
        <div class="host">
          <b>{h.ip ?? 'unknown IP'}</b>
          {#if h.hostnames.length}<span class="muted">{h.hostnames.join(', ')}</span>{/if}
          {#if boxIp && h.ip && h.ip !== boxIp}<span class="warn">not this box ({boxIp})</span>{/if}
        </div>
        <table>
          <tbody>
            {#each h.services as s (`${s.port}/${s.proto}`)}
              <tr>
                <td class="port">{s.port}/{s.proto}</td>
                <td class="svc">{s.service}</td>
                <td class="banner">{[s.product, s.version, s.extra].filter(Boolean).join(' ')}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/each}
    </section>
  {/if}

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <footer>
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
  .hint,
  .setup p,
  .setup li {
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }
  .setup ol {
    margin: 6px 0 10px;
    padding-left: 18px;
  }
  code {
    font-family: var(--font-mono);
    color: var(--code);
    font-size: 12px;
  }
  textarea {
    width: 100%;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    outline: none;
    resize: vertical;
    background: var(--bg);
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: 12px;
  }
  textarea:focus {
    border-color: var(--accent-dim);
  }
  .row {
    margin-top: 8px;
  }
  .inbox-head {
    display: flex;
    gap: 8px;
    align-items: center;
    font-size: 12.5px;
  }
  .inbox-head .path {
    flex: 1;
    overflow: hidden;
    color: var(--fg);
    font-family: var(--font-mono);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .files {
    max-height: 180px;
    overflow: auto;
    margin: 8px 0 0;
    padding: 0;
    list-style: none;
  }
  .file {
    display: flex;
    width: 100%;
    gap: 10px;
    padding: 6px 8px;
    border: 1px solid transparent;
    border-radius: 5px;
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  .file:hover:not(:disabled) {
    background: var(--hover);
  }
  .file.selected {
    border-color: var(--accent-dim);
  }
  .file:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }
  .file .name {
    flex: 1;
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  .file .meta {
    color: var(--muted);
    font-size: 11.5px;
  }
  .preview {
    max-height: 240px;
    overflow: auto;
    margin-top: 12px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
  }
  .preview h3 {
    margin: 0 0 8px;
    color: var(--accent);
    font-size: 13px;
  }
  .host {
    display: flex;
    gap: 8px;
    margin: 6px 0 4px;
    font-size: 13px;
  }
  .muted {
    color: var(--muted);
  }
  .warn {
    color: var(--danger);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }
  td {
    padding: 2px 8px 2px 0;
    vertical-align: top;
  }
  .port {
    width: 80px;
    font-family: var(--font-mono);
    color: var(--code);
  }
  .svc {
    width: 110px;
    color: var(--fg-strong);
  }
  .banner {
    color: var(--muted);
  }
  .error {
    margin: 10px 0 0;
    color: var(--danger);
    font-size: 13px;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 14px;
  }
  .ghost,
  .link,
  .secondary,
  .cmd {
    border-radius: 5px;
    font: inherit;
    cursor: pointer;
  }
  .ghost {
    padding: 7px 14px;
    border: 0;
    background: none;
    color: var(--muted);
  }
  .ghost:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .link {
    padding: 2px 6px;
    border: 0;
    background: none;
    color: var(--link);
    font-size: 12.5px;
  }
  .secondary,
  .cmd {
    padding: 6px 12px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--fg);
    font-size: 13px;
  }
  .cmd {
    margin: 4px 4px 0 0;
    padding: 3px 8px;
    font-size: 12px;
  }
  .secondary:hover:not(:disabled),
  .cmd:hover {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .secondary:disabled {
    opacity: 0.5;
  }
  .primary {
    padding: 7px 16px;
    border: 1px solid var(--accent);
    border-radius: 5px;
    background: var(--accent);
    color: var(--bg);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .primary:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
