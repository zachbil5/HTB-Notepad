<script lang="ts">
  // Other tools' output before it's stored as evidence (docs/features.md#tool-output-as-evidence): the
  // first lines as plain text, which tool it came from, which note it's filed
  // against, and any hostnames found in DNS records, each ticked by hand.
  import type { EvidencePreview, ServiceSummary } from '$lib/api';
  import { EVIDENCE_TOOLS } from '$lib/core/tools';

  interface Props {
    preview: EvidencePreview;
    services: ServiceSummary[];
    tool: string;
    /** A service note path; null for the box note. */
    target: string | null;
    takeDomain: boolean;
    hosts: string[];
  }

  let {
    preview,
    services,
    tool = $bindable(),
    target = $bindable(),
    takeDomain = $bindable(),
    hosts = $bindable(),
  }: Props = $props();

  // Rust sends only the first lines; the note keeps them all.
  const more = $derived(Math.max(0, preview.lines - preview.head.split('\n').length));
  const size = $derived(preview.bytes < 1024 ? `${preview.bytes} B` : `${(preview.bytes / 1024).toFixed(1)} KB`);
  const found = $derived(preview.suggestions.hosts.length + (preview.suggestions.domain ? 1 : 0));

  function toggle(host: string, on: boolean) {
    hosts = on ? [...hosts, host] : hosts.filter((h) => h !== host);
  }
</script>

<section class="evidence">
  <h3>{preview.lines} line{preview.lines === 1 ? '' : 's'} · {size}</h3>
  <pre>{preview.head}</pre>
  {#if more}<p class="hint">…and {more} more line{more === 1 ? '' : 's'}, all kept in the note.</p>{/if}

  <div class="fields">
    <label>
      <span>Tool</span>
      <input bind:value={tool} list="evidence-tools" maxlength="24" spellcheck="false" placeholder="gobuster" />
      <datalist id="evidence-tools">
        {#each EVIDENCE_TOOLS as t (t)}<option value={t}></option>{/each}
      </datalist>
    </label>
    <label>
      <span>File under</span>
      <select bind:value={target}>
        <option value={null}>The box note</option>
        {#each services as s (s.path)}
          <option value={s.path}>{s.port}/{s.proto} {s.service}</option>
        {/each}
      </select>
    </label>
  </div>

  {#if found}
    <fieldset>
      <legend>Hostnames found in DNS records: tick the ones to add to the box</legend>
      {#if preview.suggestions.domain}
        <label class="check">
          <input type="checkbox" bind:checked={takeDomain} />
          <span>Set domain to <code>{preview.suggestions.domain}</code></span>
        </label>
      {/if}
      {#each preview.suggestions.hosts as h (h)}
        <label class="check">
          <input type="checkbox" checked={hosts.includes(h)} onchange={(e) => toggle(h, e.currentTarget.checked)} />
          <code>{h}</code>
        </label>
      {/each}
      {#if preview.suggestions.hosts.length > 1}
        <button class="link" onclick={() => (hosts = [...preview.suggestions.hosts])}>Tick all hosts</button>
      {/if}
    </fieldset>
  {/if}
</section>

<style>
  .evidence {
    margin-top: 10px;
  }
  h3 {
    margin: 0 0 6px;
    font-size: 13px;
  }
  pre {
    max-height: 180px;
    margin: 0;
    padding: 8px 10px;
    overflow: auto;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--code-bg);
    font-family: var(--font-mono);
    font-size: 12px;
    white-space: pre;
  }
  .fields {
    display: flex;
    gap: 12px;
    margin-top: 10px;
  }
  .fields label {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 4px;
    font-size: 12.5px;
  }
  .fields span {
    color: var(--muted);
  }
  fieldset {
    margin: 10px 0 0;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    max-height: 160px;
    overflow: auto;
  }
  legend {
    padding: 0 4px;
    color: var(--muted);
    font-size: 12.5px;
  }
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 2px 0;
    font-size: 13px;
  }
  .link {
    margin-top: 4px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--link);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
</style>
