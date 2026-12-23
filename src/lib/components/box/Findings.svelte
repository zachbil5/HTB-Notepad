<script lang="ts">
  // A box's Findings view in the main pane (docs/features.md#findings): its report, kept
  // in the box's findings.md, with an Add button, and "Ready to report":
  // leads, steps marked found and mapped techniques you can add in one
  // click (the form opens prefilled). Rust reads and writes the report and
  // finds the suggestions (findings.rs); everything here is shown as plain
  // text.
  import { api, errorMessage, type BoxFindings, type FindingInput, type ReportFinding, type Severity, type Suggestion } from '$lib/api';
  import { SEVERITIES } from '$lib/core/schema';
  import { noun } from '$lib/core/plural';
  import { createCopier } from '$lib/util/copier.svelte';
  import { animate } from '$lib/components/fx/prefs.svelte';

  interface Props {
    name: string;
    /** A finding to start the form with (e.g. from a found step); cleared once used. */
    draft: FindingInput | null;
    onopen: (path: string) => void;
    /** A note was written (the tree and index refresh). */
    onchanged: () => void;
  }
  let { name, draft = $bindable(), onopen, onchanged }: Props = $props();

  const EMPTY: FindingInput = { title: '', severity: null, control: '', technique: null, source: null, evidence: '' };
  const KIND: Record<Suggestion['kind'], string> = { lead: 'Lead', step: 'Step found', technique: 'Technique' };

  let data = $state<BoxFindings | null>(null);
  let error = $state<string | null>(null);
  /** The open form: a new finding (index null) or the one being edited. */
  let form = $state<{ index: number | null; value: FindingInput } | null>(null);
  let busy = $state(false);
  /** The technique whose mapping form is open (under "Techniques without a finding"). */
  let mapping = $state<{ path: string; finding: string; control: string; severity: Severity | '' } | null>(null);
  const copier = createCopier();
  /** A short "first finding" moment (docs/features.md#findings); animated only with effects on. */
  let first = $state<{ animated: boolean } | null>(null);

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
  // A finding handed over from elsewhere opens the form once.
  $effect(() => {
    if (draft) {
      form = { index: null, value: { ...draft } };
      draft = null;
    }
  });

  function add(from?: Suggestion) {
    form = {
      index: null,
      value: from
        ? { title: from.title, severity: from.severity, control: from.control, technique: from.technique, source: from.source, evidence: from.evidence }
        : { ...EMPTY },
    };
  }

  function edit(f: ReportFinding) {
    form = { index: f.index, value: { title: f.title, severity: f.severity, control: f.control, technique: f.technique, source: f.source, evidence: f.evidence } };
  }

  async function run(op: () => Promise<void>) {
    if (busy) return;
    busy = true;
    try {
      await op();
      onchanged();
      await load(name);
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }

  const save = () =>
    run(async () => {
      if (!form) return;
      const isFirst = form.index === null && data?.findings.length === 0;
      await api.saveFinding(name, form.index, form.value);
      form = null;
      if (isFirst) {
        first = { animated: animate() };
        setTimeout(() => (first = null), 4000);
      }
    });
  const remove = (index: number) =>
    run(async () => {
      await api.deleteFinding(name, index);
      form = null;
    });
  const saveMapping = () =>
    run(async () => {
      if (!mapping) return;
      await api.setFinding(mapping.path, mapping.finding, mapping.control, mapping.severity || null);
      mapping = null;
    });

  const label = (s: Severity | null) => SEVERITIES.find((x) => x.id === s)?.label ?? 'Unrated';
</script>

{#snippet editor()}
  {#if form}
    {@const v = form.value}
    <div class="form" role="group" aria-label={form.index === null ? 'New finding' : 'Edit finding'}>
      <label class="wide">Finding <input bind:value={v.title} maxlength="120" placeholder="What's wrong, in a few words: e.g. Password reused across services" /></label>
      <label>
        Severity
        <select bind:value={v.severity}>
          <option value={null}>Unrated</option>
          {#each SEVERITIES as s (s.id)}<option value={s.id}>{s.label}</option>{/each}
        </select>
      </label>
      <label>Control <input bind:value={v.control} maxlength="60" placeholder="e.g. IA-5 Authenticator Management" /></label>
      <label>
        Technique
        <input bind:value={v.technique} maxlength="120" list="finding-techniques" placeholder="optional" />
      </label>
      <label class="wide">Evidence <textarea bind:value={v.evidence} rows="4" placeholder="What you saw and where: enough for someone to reproduce it"></textarea></label>
      <div class="actions">
        {#if form.index !== null}
          <button class="ghost delete" disabled={busy} onclick={() => remove(form!.index!)}>Delete</button>
        {/if}
        <span class="spacer"></span>
        <button class="ghost" onclick={() => (form = null)}>Cancel</button>
        <button class="primary" disabled={busy || !v.title.trim()} onclick={save}>{form.index === null ? 'Add to report' : 'Save'}</button>
      </div>
    </div>
  {/if}
{/snippet}

<div class="findings">
  <header>
    <h1>Findings <small>{name}</small></h1>
    {#if data?.findings.length}
      <button class="secondary" onclick={() => copier.copy('md', data!.markdown)}>{copier.is('md') ? 'Copied' : 'Copy report'}</button>
    {/if}
    <button class="primary" onclick={() => add()}>+ Add finding</button>
  </header>
  <p class="muted intro">
    Your report for this box: what's wrong, how serious it is and the control it breaks. Kept in
    <button class="link" onclick={() => data && onopen(data.path)}>findings.md</button>, so you can also edit it by hand.
  </p>

  {#if error}<p class="error">{error}</p>{/if}
  {#if first}
    <p class="first" class:animated={first.animated} role="status">First finding in {name}'s report. That's a pentest report started.</p>
  {/if}

  {#if form?.index === null}{@render editor()}{/if}

  {#if data}
    {#if data.findings.length === 0 && !form}
      <p class="empty">
        No findings yet. Add one, or pick something you already recorded{data.suggestions.length ? ' below' : ': log a lead (Ctrl+L) or mark a step found'}.
      </p>
    {/if}

    <ol class="list">
      {#each data.findings as f (f.index)}
        <li class="card">
          {#if form?.index === f.index}
            {@render editor()}
          {:else}
            <div class="head">
              <span class="sev {f.severity ?? 'none'}">{label(f.severity)}</span>
              <h2>{f.title}</h2>
              <button class="link small" onclick={() => edit(f)}>Edit</button>
            </div>
            {#if f.control || f.technique}
              <p class="meta">
                {#if f.control}<span>{f.control}</span>{/if}
                {#if f.technique}<button class="link" onclick={() => onopen(`techniques/${f.technique}.md`)}>{f.technique}</button>{/if}
              </p>
            {/if}
            {#if f.evidence}<p class="evidence">{f.evidence}</p>{/if}
          {/if}
        </li>
      {/each}
    </ol>

    {#if data.suggestions.length}
      <h3>Ready to report <small>{data.suggestions.length} from what you recorded</small></h3>
      <ul class="list">
        {#each data.suggestions as s (`${s.kind}|${s.source ?? s.technique}`)}
          <li class="suggestion">
            <span class="kind">{KIND[s.kind]}</span>
            <div class="what">
              <p>{s.title || s.evidence}</p>
              <small>{s.context}</small>
            </div>
            <button class="secondary" onclick={() => add(s)}>Add to report</button>
          </li>
        {/each}
      </ul>
    {/if}

    {#if data.unmapped.length}
      <details class="unmapped">
        <summary>Techniques without a finding <small>{data.unmapped.length} {noun(data.unmapped.length, 'technique')} this box used</small></summary>
        <p class="muted">Say which finding a technique represents once, and every box that uses it gets the suggestion.</p>
        <ul>
          {#each data.unmapped as u (u.path)}
            <li>
              <button class="link" onclick={() => onopen(u.path)}>{u.title}</button>
              <button class="link small" onclick={() => (mapping = mapping?.path === u.path ? null : { path: u.path, finding: '', control: '', severity: '' })}>Map</button>
              {#if mapping?.path === u.path}
                <div class="form compact">
                  <label class="wide">Finding <input bind:value={mapping.finding} maxlength="120" /></label>
                  <label>Control <input bind:value={mapping.control} maxlength="60" /></label>
                  <label>
                    Severity
                    <select bind:value={mapping.severity}>
                      <option value="">Unrated</option>
                      {#each SEVERITIES as s (s.id)}<option value={s.id}>{s.label}</option>{/each}
                    </select>
                  </label>
                  <div class="actions">
                    <span class="spacer"></span>
                    <button class="primary" disabled={busy || !mapping.finding.trim()} onclick={saveMapping}>Save</button>
                  </div>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      </details>
    {/if}

    <datalist id="finding-techniques">
      {#each data.techniques as t (t)}<option value={t}></option>{/each}
    </datalist>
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
    gap: 10px;
    align-items: center;
    max-width: 760px;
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
    letter-spacing: 0;
    text-transform: none;
  }
  .intro {
    max-width: 760px;
    margin: 6px 0 16px;
    line-height: 1.5;
  }
  .muted,
  .empty {
    color: var(--muted);
  }
  .empty {
    max-width: 760px;
    padding: 14px 16px;
    border: 1px dashed var(--border);
    border-radius: 6px;
  }
  .list {
    max-width: 760px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .card {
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
    max-width: 760px;
    margin: 24px 0 8px;
    color: var(--fg-strong);
    font-size: 14px;
  }
  /* The label carries the meaning; colour only groups. */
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
  .meta {
    display: flex;
    gap: 14px;
    margin: 6px 0 0;
    color: var(--muted);
  }
  .evidence {
    margin: 8px 0 0;
    color: var(--fg);
    line-height: 1.5;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .suggestion {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 8px 0;
    border-top: 1px solid var(--border);
  }
  .suggestion:first-child {
    border-top: 0;
  }
  .kind {
    flex-shrink: 0;
    width: 76px;
    color: var(--muted);
    font-size: 11.5px;
  }
  .what {
    flex: 1;
    min-width: 0;
  }
  .what p {
    overflow: hidden;
    margin: 0;
    color: var(--fg);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .what small {
    color: var(--muted);
    font-size: 11.5px;
  }
  .unmapped {
    max-width: 760px;
    margin-top: 24px;
  }
  .unmapped summary {
    color: var(--fg-strong);
    font-weight: 600;
    cursor: pointer;
  }
  .unmapped summary small {
    margin-left: 6px;
    color: var(--muted);
    font-weight: 400;
  }
  .unmapped ul {
    margin: 6px 0 0;
    padding: 0;
    list-style: none;
  }
  .unmapped li {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    padding: 4px 0;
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
  .link.small {
    flex-shrink: 0;
    font-size: 12px;
  }
  .form {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px 10px;
    max-width: 760px;
    margin: 0 0 12px;
    padding: 12px 14px;
    border: 1px solid var(--accent-dim);
    border-radius: 6px;
    background: var(--panel);
  }
  .card .form {
    margin: 0;
    padding: 0;
    border: 0;
  }
  .form.compact {
    flex-basis: 100%;
    margin: 4px 0 8px;
  }
  .form .wide,
  .form .actions {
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
  select,
  textarea {
    padding: 6px 9px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 13px;
  }
  textarea {
    resize: vertical;
    line-height: 1.5;
  }
  .actions {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .spacer {
    flex: 1;
  }
  .primary,
  .ghost,
  .secondary {
    padding: 5px 14px;
  }
  .delete:hover {
    color: var(--danger);
  }
  .error {
    color: var(--danger);
  }
  .first {
    max-width: 760px;
    margin: 0 0 12px;
    padding: 8px 12px;
    border: 1px solid var(--accent-dim);
    border-radius: 6px;
    color: var(--accent);
  }
  .first.animated {
    animation: pop 0.5s ease-out;
  }
  @keyframes pop {
    0% {
      opacity: 0;
      transform: translateY(-6px) scale(0.97);
    }
    60% {
      transform: translateY(0) scale(1.02);
    }
    100% {
      opacity: 1;
      transform: none;
    }
  }
</style>
