<script lang="ts">
  // The Summary view in the main pane: vault_summary laid out as headline
  // tiles, the independence trend and the boxes, with the breakdowns and
  // ranked lists under "More stats". All the counting is in Rust (summary.rs);
  // this only lays it out and reports clicks on notes.
  import { onMount } from 'svelte';
  import { api, errorMessage, type Count, type Summary } from '$lib/api';
  import { DIFFICULTIES, OSES, PHASES } from '$lib/core/schema';
  import BarList, { type Bar } from './BarList.svelte';
  import SummaryBoxes from './SummaryBoxes.svelte';
  import Independence from './Independence.svelte';
  import { noun } from '$lib/core/plural';
  import { readFlag, writeFlag } from '$lib/state/storage';

  interface Props {
    onopen: (path: string) => void;
  }
  let { onopen }: Props = $props();

  let s = $state<Summary | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(false);
  /** "More stats" starts closed so the headline reads first; remembered. */
  let moreOpen = $state(readFlag('summary-more', false));
  function setMore(open: boolean) {
    moreOpen = open;
    writeFlag('summary-more', open);
  }

  async function load() {
    loading = true;
    try {
      s = await api.vaultSummary();
      error = null;
    } catch (e) {
      error = errorMessage(e);
    } finally {
      loading = false;
    }
  }
  onMount(load);

  /** Fixed-order breakdown rows, labelled from the shared choice lists. */
  const choiceBars = (counts: Count[], choices: readonly { id: string; label: string }[]): Bar[] =>
    counts.map((c) => ({ key: c.label, label: choices.find((x) => x.id === c.label)?.label ?? c.label, count: c.count }));
</script>

<div class="summary">
  <header>
    <h1>Summary</h1>
    <button class="refresh" onclick={load} disabled={loading}>{loading ? 'Refreshing…' : 'Refresh'}</button>
  </header>

  {#if error}
    <p class="error">{error}</p>
  {:else if !s}
    <p class="muted">Loading…</p>
  {:else}
    <div class="tiles">
      <div><b>{s.boxes.length}</b><span>{noun(s.boxes.length, 'box', 'boxes')}{s.retired ? ` · ${s.retired} retired` : ''}</span></div>
      <div><b>{s.userOwned}</b><span>user owned</span></div>
      <div><b>{s.rootOwned}</b><span>root owned</span></div>
      <div>
        <b>{s.timeToUser.median ?? '—'}</b><span>median to user{s.timeToUser.fastest ? ` · best ${s.timeToUser.fastest}` : ''}</span>
      </div>
      <div>
        <b>{s.timeToRoot.median ?? '—'}</b><span>median to root{s.timeToRoot.fastest ? ` · best ${s.timeToRoot.fastest}` : ''}</span>
      </div>
      <div>
        <b>{s.timeline.leads}</b><span>{noun(s.timeline.leads, 'lead')} · {s.timeline.deadEnds} {noun(s.timeline.deadEnds, 'dead end')}</span>
      </div>
    </div>

    <Independence data={s.independence} />

    <section>
      <h2>Boxes</h2>
      <SummaryBoxes rows={s.boxes} {onopen} />
      {#each s.broken as [name, err] (name)}
        <p class="error">{name}: {err}</p>
      {/each}
    </section>
    <details class="more" open={moreOpen} ontoggle={(e) => setMore((e.currentTarget as HTMLDetailsElement).open)}>
      <summary>More stats <small>breakdowns, techniques, playbooks, services, loot</small></summary>
      <div class="grid three">
        <section>
          <h2>By difficulty</h2>
          <BarList items={choiceBars(s.byDifficulty, DIFFICULTIES)} unit="box" units="boxes" empty="" />
        </section>
        <section>
          <h2>By OS</h2>
          <BarList items={choiceBars(s.byOs, OSES)} unit="box" units="boxes" empty="" />
        </section>
        <section>
          <h2>By phase</h2>
          <BarList items={choiceBars(s.byPhase, PHASES)} unit="box" units="boxes" empty="" />
        </section>
      </div>

      <div class="grid two">
        <section>
          <h2>Techniques used <small>boxes linking each</small></h2>
          <BarList
            items={s.techniques.map((t) => ({ key: t.path, label: t.title, count: t.boxes, path: t.path }))}
            unit="box" units="boxes"
            empty="No technique linked from a box yet. Write [[Technique name]] in a box note."
            {onopen}
          />
          {#if s.unusedTechniques.length}
            <p class="note">
              Not linked yet:
              {#each s.unusedTechniques as t, i (t.path)}{i ? ', ' : ''}<button class="link" onclick={() => onopen(t.path)}>{t.title}</button>{/each}
            </p>
          {/if}
        </section>
        <section>
          <h2>Playbooks used <small>boxes with marked steps</small></h2>
          <BarList
            items={s.playbooks.map((p) => ({
              key: p.id,
              label: p.title,
              sub: `${p.done} done · ${p.found} found${p.skipped ? ` · ${p.skipped} skipped` : ''}`,
              count: p.boxes,
              path: p.path,
            }))}
            unit="box" units="boxes"
            empty="No playbook steps marked yet."
            {onopen}
          />
        </section>
        <section>
          <h2>Steps that found something <small>times marked found</small></h2>
          <BarList
            items={s.productiveSteps.map((p) => ({ key: `${p.playbook}|${p.ask}`, label: p.ask, sub: p.playbook, count: p.found }))}
            unit="find"
            empty="Mark a playbook step as found and it shows up here."
          />
        </section>
        <section>
          <h2>Services seen most <small>boxes running each</small></h2>
          <BarList
            items={s.services.map((c) => ({ key: c.label, label: c.label, count: c.count }))}
            unit="box" units="boxes"
            empty="Import a scan into a box to see its services here."
          />
        </section>
      </div>

      <section>
        <h2>Loot and timeline</h2>
        <p class="totals">
          <span><b>{s.loot.credentials}</b> {noun(s.loot.credentials, 'credential')}</span>
          <span><b>{s.loot.users}</b> {noun(s.loot.users, 'user')}</span>
          <span><b>{s.loot.hashes}</b> {noun(s.loot.hashes, 'hash', 'hashes')} ({s.loot.cracked} cracked)</span>
          <span><b>{s.loot.userFlags}</b> {noun(s.loot.userFlags, 'user flag')}</span>
          <span><b>{s.loot.rootFlags}</b> {noun(s.loot.rootFlags, 'root flag')}</span>
          <span><b>{s.timeline.entries}</b> {noun(s.timeline.entries, 'timeline entry', 'timeline entries')}</span>
        </p>
      </section>
    </details>
  {/if}
</div>

<style>
  .summary {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 18px 28px 40px;
    font-size: 13px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 14px;
  }
  h1 {
    flex: 1;
    margin: 0;
    color: var(--fg-strong);
    font-size: 20px;
  }
  .refresh {
    padding: 4px 12px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  .refresh:hover:not(:disabled) {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 8px;
  }
  .tiles div {
    display: flex;
    flex-direction: column;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
  }
  .tiles b {
    color: var(--fg-strong);
    font-size: 20px;
    font-variant-numeric: tabular-nums;
  }
  .tiles span {
    color: var(--muted);
    font-size: 11.5px;
  }
  .grid {
    display: grid;
    gap: 8px 28px;
  }
  .grid.three {
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  }
  .grid.two {
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
  }
  section {
    margin-top: 20px;
  }
  h2 {
    margin: 0 0 8px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
  }
  h2 small {
    margin-left: 6px;
    font-weight: 400;
    letter-spacing: 0;
    text-transform: none;
  }
  .note {
    margin: 8px 0 0;
    color: var(--muted);
    font-size: 12px;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--link);
    font: inherit;
    cursor: pointer;
  }
  .totals {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 18px;
    margin: 0;
    color: var(--muted);
  }
  .totals b {
    color: var(--fg-strong);
  }
  .muted {
    color: var(--muted);
  }
  .more {
    margin-top: 24px;
    padding-top: 12px;
    border-top: 1px solid var(--border);
  }
  .more summary {
    color: var(--fg-strong);
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
  }
  .more summary small {
    margin-left: 6px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 400;
  }
</style>
