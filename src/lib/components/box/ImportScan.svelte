<script lang="ts">
  // Import into a box: nmap output (parsed into services) or other tools'
  // output (stored as evidence, docs/features.md#tool-output-as-evidence), chosen by an explicit toggle.
  // Paste it, or pick a file from the VM shared-folder inbox. Always
  // previewed first; what's stored is exactly what was previewed.
  import { onMount } from 'svelte';
  import {
    api,
    errorMessage,
    type EvidencePreview as Evidence,
    type EvidenceResult,
    type ImportResult,
    type InboxStatus,
    type ScanPreview,
    type ServiceSummary,
  } from '$lib/api';
  import EvidencePreview from '$lib/components/box/import/EvidencePreview.svelte';
  import InboxFiles from '$lib/components/box/import/InboxFiles.svelte';
  import InboxSetup from '$lib/components/box/import/InboxSetup.svelte';
  import ScanPreviewTable from '$lib/components/box/import/ScanPreviewTable.svelte';

  interface Props {
    boxName: string;
    boxIp: string | null;
    services: ServiceSummary[];
    /** Called after a successful nmap import. */
    onimported: (r: ImportResult) => void;
    /** Called after evidence was added. */
    onevidence: (r: EvidenceResult) => void;
    oncancel: () => void;
  }

  let { boxName, boxIp, services, onimported, onevidence, oncancel }: Props = $props();

  let kind = $state<'nmap' | 'evidence'>('nmap');
  let tab = $state<'paste' | 'inbox'>('paste');
  let text = $state('');
  let preview = $state<ScanPreview | null>(null);
  let evidence = $state<Evidence | null>(null);
  let source = $state<{ kind: 'paste' } | { kind: 'inbox'; file: string } | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let inbox = $state<InboxStatus | null>(null);
  let textarea = $state<HTMLTextAreaElement>();
  // Evidence choices, set in the preview.
  let tool = $state('');
  let target = $state<string | null>(null);
  let takeDomain = $state(false);
  let hosts = $state<string[]>([]);

  const waiting = $derived(inbox?.files.filter((f) => !f.rejected).length ?? 0);
  const ready = $derived(kind === 'nmap' ? !!preview : !!evidence && tool.trim() !== '');
  const targetService = $derived(services.find((s) => s.path === target));
  const targetLabel = $derived(
    target === null ? boxName : targetService ? `${targetService.port}/${targetService.proto} ${targetService.service}` : 'the service note',
  );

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

  function clearPreview() {
    preview = null;
    evidence = null;
    source = null;
  }

  function switchKind(k: typeof kind) {
    kind = k;
    clearPreview();
  }

  /** A new evidence preview: nothing ticked, the tool guessed if it can be. */
  function showEvidence(p: Evidence) {
    evidence = p;
    if (p.toolHint) tool = p.toolHint;
    takeDomain = false;
    hosts = [];
  }

  const refreshInbox = () => attempt(async () => void (inbox = await api.listInbox()));

  const chooseInbox = () =>
    attempt(async () => {
      const s = await api.pickInbox();
      if (s) inbox = s;
    });

  const previewPaste = () =>
    attempt(async () => {
      clearPreview();
      if (!text.trim()) return;
      if (kind === 'nmap') preview = await api.previewScan(text);
      else showEvidence(await api.previewEvidence(boxName, text));
      source = { kind: 'paste' };
    });

  const previewFile = (file: string) =>
    attempt(async () => {
      clearPreview();
      if (kind === 'nmap') preview = await api.previewInbox(file);
      else showEvidence(await api.previewInboxEvidence(boxName, file));
      source = { kind: 'inbox', file };
    });

  async function doImport() {
    if (!source || busy || !ready) return;
    const from = source;
    busy = true;
    await attempt(async () => {
      if (kind === 'nmap') {
        onimported(from.kind === 'paste' ? await api.importScan(boxName, text) : await api.importInbox(boxName, from.file));
        return;
      }
      const input = { tool, target, domain: takeDomain ? (evidence?.suggestions.domain ?? null) : null, hosts };
      onevidence(
        from.kind === 'paste'
          ? await api.addEvidence(boxName, text, input)
          : await api.addInboxEvidence(boxName, from.file, input),
      );
    });
    busy = false;
  }
</script>

<div class="import">
  <div class="kind" role="radiogroup" aria-label="What to import">
    <button role="radio" aria-checked={kind === 'nmap'} class:on={kind === 'nmap'} onclick={() => switchKind('nmap')}>
      nmap scan
    </button>
    <button role="radio" aria-checked={kind === 'evidence'} class:on={kind === 'evidence'} onclick={() => switchKind('evidence')}>
      Other tool output
    </button>
  </div>

  <nav class="tabs">
    <button class:active={tab === 'paste'} onclick={() => (tab = 'paste')}>Paste output</button>
    <button class:active={tab === 'inbox'} onclick={() => (tab = 'inbox')}>
      Inbox{#if waiting}<span class="count">{waiting}</span>{/if}
    </button>
  </nav>

  {#if tab === 'paste'}
    {#if kind === 'nmap'}
      <p class="hint">Paste nmap output: normal (<code>-oN</code>), grepable (<code>-oG</code>) or XML (<code>-oX</code>).</p>
    {:else}
      <p class="hint">
        Paste output from any other tool (dig, gobuster, enum4linux…). It's kept as-is in its own note, never run or
        rendered, and linked from the note you choose.
      </p>
    {/if}
    <textarea
      bind:this={textarea}
      bind:value={text}
      rows="9"
      spellcheck="false"
      placeholder={kind === 'nmap'
        ? `Nmap scan report for ${boxIp ?? '10.10.10.x'}\nPORT   STATE SERVICE VERSION\n22/tcp open  ssh     OpenSSH ...`
        : '; <<>> DiG 9.18 <<>> axfr @10.10.11.x box.htb\nbox.htb.  604800  IN  SOA  ...'}
      oninput={clearPreview}
    ></textarea>
    {#if !preview && !evidence}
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
  {#if evidence}
    <EvidencePreview preview={evidence} {services} bind:tool bind:target bind:takeDomain bind:hosts />
  {/if}

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <footer class="dialog-footer">
    <button class="ghost" onclick={oncancel}>Cancel</button>
    <button class="primary" disabled={!ready || busy} onclick={doImport}>
      {kind === 'nmap' ? `Import into ${boxName}` : `Add to ${targetLabel}`}
    </button>
  </footer>
</div>

<style>
  .import {
    padding: 4px 20px 16px;
  }
  .kind {
    display: inline-flex;
    margin-bottom: 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden;
  }
  .kind button {
    padding: 5px 12px;
    border: 0;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .kind button.on {
    background: var(--active);
    color: var(--fg-strong);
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

  /* Shared with the inbox and preview parts inside this dialog. */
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
