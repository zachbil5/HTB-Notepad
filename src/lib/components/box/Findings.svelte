<script lang="ts">
  // A box's Findings view in the main pane (DESIGN §5.12): the findings of
  // the techniques its notes link to, most severe first, like a short
  // pentest report, and the linked techniques not mapped to a finding yet,
  // each with a small form that writes `finding:`, `control:` and
  // `severity:` into the technique note. Rust compiles the list
  // (findings.rs); note text is shown as plain text only.
  import { api, errorMessage, type BoxFindings, type Evidence, type Severity } from '$lib/api';
  import { SEVERITIES } from '$lib/core/schema';
  import { noun } from '$lib/core/plural';
  import { createCopier } from '$lib/util/copier.svelte';

  interface Props {
    name: string;
    onopen: (path: string) => void;
    /** A technique note was written (the tree and index refresh). */
    onchanged: () => void;
  }
  let { name, onopen, onchanged }: Props = $props();

  let data = $state<BoxFindings | null>(null);
  let error = $state<string | null>(null);
  /** The technique whose form is open, and its fields. */
  let editing = $state<string | null>(null);
  let finding = $state('');
  let control = $state('');
  let severity = $state<Severity | ''>('');
  let busy = $state(false);
  const copier = createCopier();

  async function load(box: string) {
    try {
      const d = await api.boxFindings(box);
      if (box === name) [data, error] = [d, null];
    } catch (e) {
      error = errorMessage(e);
    }
  }
  $effect(() => {
    void load(name);
  });

  function edit(path: string, f = '', c = '', s: Severity | null = null) {
    if (editing === path) {
      editing = null;
      return;
    }
    [editing, finding, control, severity] = [path, f, c, s ?? ''];
  }

  async function save(path: string) {
    if (busy) return;
    busy = true;
    try {
      await api.setFinding(path, finding, control, severity || null);
      editing = null;
      onchanged();
      await load(name);
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }

  const label = (s: Severity | null) => SEVERITIES.find((x) => x.id === s)?.label ?? 'Unrated';
</script>

{#snippet evidence(list: Evidence[])}
  {#if list.length}
    <ul class="evidence">
      {#each list as e (e.path)}
        <li>
          <button class="link" onclick={() => onopen(e.path)}>{e.title}</button>
          <code>{e.line}</code>
        </li>
      {/each}
    </ul>
  {/if}
{/snippet}

{#snippet form(path: string)}
  <div class="form">
    <label class="wide">Finding <input bind:value={finding} maxlength="120" placeholder="e.g. Password reuse across services" /></label>
    <label>Control <input bind:value={control} maxlength="60" placeholder="e.g. IA-5 Authenticator Management" /></label>
    <label>
      Severity
      <select bind:value={severity}>
        <option value="">Unrated</option>
        {#each SEVERITIES as s (s.id)}<option value={s.id}>{s.label}</option>{/each}
      </select>
    </label>
    <div class="actions">
      <button class="ghost" onclick={() => (editing = null)}>Cancel</button>
      <button class="primary" disabled={busy} onclick={() => save(path)}>{finding.trim() ? 'Save' : 'Clear mapping'}</button>
    </div>
  </div>
{/snippet}

<div class="findings">
  <header>
    <h1>Findings <small>{name}</small></h1>
    {#if data?.findings.length}
      <button class="secondary" onclick={() => copier.copy('md', data!.markdown)}>
        {copier.is('md') ? 'Copied' : 'Copy as markdown'}
      </button>
    {/if}
  </header>
  <p class="muted intro">
    From the techniques this box's notes link to. A technique note says which finding it is with <code>finding:</code>,
    <code>control:</code> and <code>severity:</code> in its frontmatter, or map it below.
  </p>

  {#if error}
    <p class="error">{error}</p>
  {/if}

  {#if data}
    {#if data.findings.length === 0 && data.unmapped.length === 0}
      <p class="muted">No technique linked from this box yet. Write <code>[[Password reuse]]</code> in a note, then map it to a finding here.</p>
    {/if}

    {#if data.findings.length}
      <ol class="list">
        {#each data.findings as f (f.techniquePath)}
          <li class="finding">
            <div class="head">
              <span class="sev {f.severity ?? 'none'}">{label(f.severity)}</span>
              <h2>{f.title}</h2>
              <button class="link small" onclick={() => edit(f.techniquePath, f.title, f.control, f.severity)}>Edit</button>
            </div>
            <dl>
              {#if f.control}<dt>Control</dt><dd>{f.control}</dd>{/if}
              <dt>Technique</dt>
              <dd><button class="link" onclick={() => onopen(f.techniquePath)}>{f.technique}</button></dd>
            </dl>
            {@render evidence(f.evidence)}
            {#if editing === f.techniquePath}{@render form(f.techniquePath)}{/if}
          </li>
        {/each}
      </ol>
    {/if}

    {#if data.unmapped.length}
      <h3>Not mapped yet <small>{data.unmapped.length} {noun(data.unmapped.length, 'technique')}</small></h3>
      <ul class="list">
        {#each data.unmapped as u (u.path)}
          <li class="finding unmapped">
            <div class="head">
              <button class="link title" onclick={() => onopen(u.path)}>{u.title}</button>
              <button class="link small" aria-expanded={editing === u.path} onclick={() => edit(u.path)}>+ Map to a finding</button>
            </div>
            {@render evidence(u.evidence)}
            {#if editing === u.path}{@render form(u.path)}{/if}
          </li>
        {/each}
      </ul>
    {/if}
  {:else if !error}
    <p class="muted">Loading…</p>
  {/if}
</div>

<style>
  .findings {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 18px 28px 40px;
    font-size: 13px;
  }
  header {
    display: flex;
    gap: 12px;
    align-items: center;
  }
  h1 {
    flex: 1;
    margin: 0;
    color: var(--fg-strong);
    font-size: 20px;
  }
  h1 small,
  h3 small {
    margin-left: 6px;
    color: var(--muted);
    font-size: 13px;
    font-weight: 400;
  }
  .intro {
    max-width: 720px;
    margin: 6px 0 16px;
    line-height: 1.5;
  }
  .muted {
    color: var(--muted);
  }
  code {
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .list {
    max-width: 760px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .finding {
    margin-bottom: 10px;
    padding: 12px 14px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
  }
  .head {
    display: flex;
    gap: 10px;
    align-items: baseline;
  }
  h2 {
    flex: 1;
    margin: 0;
    color: var(--fg-strong);
    font-size: 14px;
    overflow-wrap: anywhere;
  }
  h3 {
    margin: 22px 0 8px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
  }
  h3 small {
    font-size: 11.5px;
    letter-spacing: 0;
    text-transform: none;
  }
  /* The label carries the meaning; the border only groups. */
  .sev {
    flex-shrink: 0;
    min-width: 64px;
    padding: 1px 8px;
    border: 1px solid var(--border);
    border-radius: 999px;
    color: var(--fg);
    font-size: 11.5px;
    font-weight: 600;
    text-align: center;
  }
  .sev.critical,
  .sev.high {
    border-color: var(--danger);
    color: var(--danger);
  }
  .sev.medium {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .sev.none {
    color: var(--muted);
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 3px 12px;
    margin: 8px 0 0;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .evidence {
    margin: 8px 0 0;
    padding: 8px 0 0;
    border-top: 1px solid var(--border);
    list-style: none;
  }
  .evidence li {
    display: flex;
    gap: 10px;
    align-items: baseline;
    padding: 1px 0;
  }
  .evidence code {
    overflow: hidden;
    color: var(--muted);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .unmapped .head {
    justify-content: space-between;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--link);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
  }
  .link.title {
    color: var(--fg-strong);
    font-weight: 600;
  }
  .link.small {
    flex-shrink: 0;
    font-size: 12px;
  }
  .form {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 140px;
    gap: 8px 10px;
    margin-top: 10px;
  }
  .form .wide {
    grid-column: 1 / -1;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 3px;
    color: var(--muted);
    font-size: 11.5px;
  }
  input,
  select {
    padding: 6px 9px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 13px;
  }
  .actions {
    display: flex;
    grid-column: 1 / -1;
    gap: 8px;
    justify-content: flex-end;
  }
  .primary,
  .ghost {
    padding: 5px 14px;
  }
  .error {
    color: var(--danger);
  }
</style>
