<script lang="ts">
  // The Drill view in the main pane (docs/features.md#recall-drills): pick a deck, then go
  // through today's cards: recall, show the answer, grade it. Rust picks
  // the cards and schedules them (drills.rs); this lays them out. Card text
  // from your notes is shown as plain text. Keys: Space shows the answer,
  // 1 to 4 grade it.
  import { onMount } from 'svelte';
  import { api, errorMessage, type Card, type Drill, type Grade } from '$lib/api';
  import { noun } from '$lib/core/plural';
  import { fx } from '$lib/components/fx/prefs.svelte';

  interface Props {
    onopen: (path: string) => void;
    /** A grade was saved (drills.md may be new, so the tree refreshes). */
    ongraded: () => void;
  }
  let { onopen, ongraded }: Props = $props();

  const GRADES: { id: Grade; label: string; key: string }[] = [
    { id: 'again', label: 'Again', key: '1' },
    { id: 'hard', label: 'Hard', key: '2' },
    { id: 'good', label: 'Good', key: '3' },
    { id: 'easy', label: 'Easy', key: '4' },
  ];

  let overview = $state<Drill | null>(null);
  let error = $state<string | null>(null);
  /** The session: cards left (Again puts a card back at the end), how many were done. */
  let queue = $state<Card[] | null>(null);
  let done = $state(0);
  let shown = $state(false);
  let busy = $state(false);
  let deckTitle = $state('');
  /** Whether this session already reported a grade. */
  let told = false;

  const card = $derived(queue?.[0] ?? null);

  async function load() {
    try {
      overview = await api.drillOverview();
      error = null;
    } catch (e) {
      error = errorMessage(e);
    }
  }
  onMount(load);

  async function start(deck: string, title: string) {
    try {
      queue = await api.drillSession(deck);
      [done, shown, deckTitle, told] = [0, false, title, false];
    } catch (e) {
      error = errorMessage(e);
    }
  }

  async function grade(g: Grade) {
    const c = card;
    if (!c || !shown || busy) return;
    busy = true;
    try {
      await api.gradeCard(c.id, g);
      // Once per session is enough: after the first grade drills.md exists.
      if (!told) {
        told = true;
        ongraded();
      }
      const rest = queue!.slice(1);
      // Again: once more before the session ends.
      queue = g === 'again' ? [...rest, { ...c, new: false }] : rest;
      if (g !== 'again') done += 1;
      shown = false;
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }

  async function finish() {
    queue = null;
    await load();
  }

  function onkeydown(e: KeyboardEvent) {
    if (!card || e.ctrlKey || e.metaKey || e.altKey) return;
    const t = e.target as HTMLElement | null;
    if (t && (t.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(t.tagName))) return;
    if (!shown && (e.key === ' ' || e.key === 'Enter')) {
      e.preventDefault();
      shown = true;
    } else if (shown) {
      const g = GRADES.find((x) => x.key === e.key);
      if (g) {
        e.preventDefault();
        void grade(g.id);
      }
    }
  }
</script>

<svelte:window {onkeydown} />

<div class="drill">
  <header>
    <h1>Drill</h1>
    <span class="muted">About five minutes between boxes</span>
    {#if fx.effects && overview?.streak}
      <span class="streak" title="Days in a row with at least one card">
        <b>{overview.streak}</b>-day streak{overview.drilledToday ? '' : ' · drill today to keep it'}
      </span>
    {/if}
  </header>

  {#if error}
    <p class="error">{error}</p>
  {/if}

  {#if queue && card}
    <div class="session">
      <p class="progress">
        {deckTitle} · {done} done · {queue.length} left{card.new ? ' · new card' : ''}
      </p>
      <article class="card">
        <p class="front" class:mono={!card.path}>{card.front}</p>
        <p class="prompt">{card.prompt}</p>
        {#if shown}
          <dl>
            {#each card.back as f (f.label)}
              <dt>{f.label}</dt>
              <dd>{f.text}</dd>
            {/each}
          </dl>
          {#if card.path}
            <button class="link" onclick={() => onopen(card.path!)}>Open the note</button>
          {/if}
        {/if}
      </article>
      {#if shown}
        <div class="grades" role="group" aria-label="How well did you recall it?">
          {#each GRADES as g (g.id)}
            <button class="grade {g.id}" disabled={busy} onclick={() => grade(g.id)}>
              {g.label}<kbd>{g.key}</kbd>
            </button>
          {/each}
        </div>
      {:else}
        <button class="primary reveal" onclick={() => (shown = true)}>Show answer <kbd>Space</kbd></button>
      {/if}
    </div>
  {:else if queue}
    <div class="session">
      <p class="finished">Done: {done} {noun(done, 'card')} reviewed. Cards you knew come back later; the rest sooner.</p>
      <button class="primary" onclick={finish}>Back to decks</button>
    </div>
  {:else if overview}
    <div class="decks">
      {#each overview.decks as d (d.id)}
        <section class="deck">
          <h2>{d.title}</h2>
          <p class="counts">
            <b>{d.due}</b> due · <b>{d.new}</b> new · {d.total} {noun(d.total, 'card')}
          </p>
          {#if d.id === 'techniques' && d.total === 0}
            <p class="muted">
              Write a technique note's "What it is" or "When to use it" and it becomes a card.
              {#if overview.unwritten}{overview.unwritten} {noun(overview.unwritten, 'note')} still empty.{/if}
            </p>
          {:else if d.id === 'techniques' && overview.unwritten}
            <p class="muted">{overview.unwritten} more {noun(overview.unwritten, 'note')} still empty.</p>
          {:else if d.id === 'ports'}
            <p class="muted">A port: name the service, your first move and the control it maps to.</p>
          {/if}
          <button class="primary" disabled={d.session === 0} onclick={() => start(d.id, d.title)}>
            {d.session === 0 ? 'All caught up' : `Start: ${d.session} ${noun(d.session, 'card')}`}
          </button>
        </section>
      {/each}
    </div>
  {:else if !error}
    <p class="muted">Loading…</p>
  {/if}
</div>

<style>
  .drill {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 18px 28px 40px;
    font-size: 13px;
  }
  header {
    display: flex;
    gap: 12px;
    align-items: baseline;
    margin-bottom: 16px;
  }
  h1 {
    margin: 0;
    color: var(--fg-strong);
    font-size: 20px;
  }
  /* Effects only: a small reward for coming back. */
  .streak {
    margin-left: auto;
    padding: 2px 10px;
    border: 1px solid var(--accent-dim);
    border-radius: 999px;
    color: var(--accent);
    font-size: 12px;
  }
  .streak b {
    font-variant-numeric: tabular-nums;
  }
  .muted {
    color: var(--muted);
  }
  .decks {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 12px;
    max-width: 760px;
  }
  .deck {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 14px 16px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
  }
  .deck p {
    margin: 0;
  }
  .deck .primary {
    align-self: flex-start;
    margin-top: 6px;
  }
  h2 {
    margin: 0;
    color: var(--fg-strong);
    font-size: 15px;
  }
  .counts {
    color: var(--muted);
  }
  .counts b {
    color: var(--fg-strong);
    font-variant-numeric: tabular-nums;
  }
  .session {
    max-width: 640px;
  }
  .progress {
    margin: 0 0 8px;
    color: var(--muted);
    font-size: 12px;
  }
  .card {
    padding: 22px 24px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--panel);
  }
  .front {
    margin: 0;
    color: var(--fg-strong);
    font-size: 24px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .front.mono {
    font-family: var(--font-mono);
  }
  .prompt {
    margin: 6px 0 0;
    color: var(--muted);
  }
  dl {
    margin: 18px 0 0;
    padding-top: 14px;
    border-top: 1px solid var(--border);
  }
  dt {
    margin-top: 10px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.5px;
    text-transform: uppercase;
  }
  dt:first-child {
    margin-top: 0;
  }
  dd {
    margin: 3px 0 0;
    color: var(--fg);
    font-size: 14px;
    line-height: 1.5;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .link {
    margin-top: 12px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--link);
    font: inherit;
    cursor: pointer;
  }
  .reveal {
    margin-top: 14px;
  }
  .grades {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
    margin-top: 14px;
  }
  .grade {
    display: flex;
    gap: 8px;
    align-items: center;
    justify-content: center;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    cursor: pointer;
  }
  .grade:hover:not(:disabled) {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .grade.good {
    border-color: var(--accent-dim);
  }
  kbd {
    padding: 0 4px;
    border: 1px solid var(--border);
    border-radius: 3px;
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 11px;
  }
  .primary kbd {
    border-color: currentColor;
    color: inherit;
  }
  .finished {
    margin: 0 0 12px;
    color: var(--fg);
    font-size: 14px;
  }
  .error {
    color: var(--danger);
  }
</style>
