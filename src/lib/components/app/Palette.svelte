<script lang="ts" module>
  export interface PaletteCommand {
    id: string;
    label: string;
    hint?: string;
    run: () => void;
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type SearchHit } from '$lib/api';
  import { SEARCH_DEBOUNCE_MS } from '$lib/core/timings';

  interface Props {
    notes: { path: string; name: string }[];
    commands: PaletteCommand[];
    onopen: (path: string) => void;
    onclose: () => void;
  }

  let { notes, commands, onopen, onclose }: Props = $props();

  type Item =
    | { kind: 'command'; key: string; cmd: PaletteCommand }
    | { kind: 'note'; key: string; path: string; name: string }
    | { kind: 'hit'; key: string; hit: SearchHit };

  let query = $state('');
  let hits = $state<SearchHit[]>([]);
  let active = $state(0);
  let input: HTMLInputElement;
  let list = $state<HTMLUListElement>();
  let seq = 0;

  /** Subsequence fuzzy match; higher is better, -1 means no match. */
  function score(q: string, text: string): number {
    if (!q) return 0;
    const t = text.toLowerCase();
    let ti = 0;
    let s = 0;
    let streak = 0;
    for (const ch of q) {
      const i = t.indexOf(ch, ti);
      if (i < 0) return -1;
      streak = i === ti ? streak + 1 : 0;
      s += 1 + streak * 2 + (i === 0 || /[\s/_.-]/.test(t[i - 1]) ? 3 : 0);
      ti = i + 1;
    }
    return s - t.length * 0.02;
  }

  const q = $derived(query.trim().toLowerCase());

  const items = $derived.by((): Item[] => {
    // Commands and note names are ranked together; full-text hits come after.
    const ranked: { item: Item; s: number }[] = commands
      .map((cmd) => ({ item: { kind: 'command' as const, key: `c:${cmd.id}`, cmd }, s: score(q, cmd.label) + 1 }))
      .filter((x) => x.s >= 1);
    if (q) {
      for (const n of notes) {
        const byName = score(q, n.name);
        const s = Math.max(byName < 0 ? -1 : byName + 2, score(q, n.path));
        if (s >= 0) ranked.push({ item: { kind: 'note', key: `n:${n.path}`, path: n.path, name: n.name }, s });
      }
    }
    const top = q ? ranked.sort((a, b) => b.s - a.s).slice(0, 14) : ranked.slice(0, 8);
    const seen = new Set(top.flatMap(({ item }) => (item.kind === 'note' ? [item.path] : [])));
    const hitItems = hits
      .filter((h) => !seen.has(h.path) || h.snippet.includes('\u0002'))
      .map((hit) => ({ kind: 'hit' as const, key: `h:${hit.path}`, hit }));
    return [...top.map(({ item }) => item), ...hitItems];
  });

  // Full-text search, debounced; stale responses are dropped.
  $effect(() => {
    const text = query.trim();
    const mine = ++seq;
    if (text.length < 2) {
      hits = [];
      return;
    }
    const t = setTimeout(async () => {
      try {
        const r = await api.search(text);
        if (mine === seq) hits = r;
      } catch {
        if (mine === seq) hits = [];
      }
    }, SEARCH_DEBOUNCE_MS);
    return () => clearTimeout(t);
  });

  $effect(() => {
    void items.length;
    active = Math.min(active, Math.max(0, items.length - 1));
  });

  onMount(() => input.focus());

  function choose(item: Item | undefined) {
    if (!item) return;
    onclose();
    if (item.kind === 'command') item.cmd.run();
    else onopen(item.kind === 'note' ? item.path : item.hit.path);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const n = items.length;
      if (!n) return;
      active = (active + (e.key === 'ArrowDown' ? 1 : n - 1)) % n;
      list?.querySelector(`[data-i="${active}"]`)?.scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'Enter') {
      e.preventDefault();
      choose(items[active]);
    }
  }

  /** Split an FTS snippet into plain/highlighted parts (rendered as text, never HTML). */
  function parts(snippet: string): { text: string; mark: boolean }[] {
    const out: { text: string; mark: boolean }[] = [];
    for (const [i, chunk] of snippet.split('\u0002').entries()) {
      if (i === 0) {
        out.push({ text: chunk, mark: false });
        continue;
      }
      const [marked, rest = ''] = chunk.split('\u0003');
      out.push({ text: marked, mark: true }, { text: rest, mark: false });
    }
    return out.filter((p) => p.text);
  }

  const folder = (p: string) => (p.includes('/') ? p.slice(0, p.lastIndexOf('/')) : '');
</script>

<div class="palette">
  <input
    bind:this={input}
    bind:value={query}
    {onkeydown}
    placeholder="Search notes and text, or run a command…"
    spellcheck="false"
    aria-label="Search"
    aria-controls="palette-results"
  />
  <ul id="palette-results" bind:this={list} role="listbox">
    {#each items as item, i (item.key)}
      {@const kindLabel = item.kind === 'command' ? 'command' : item.kind === 'note' ? 'note' : 'text'}
      <li role="option" aria-selected={i === active} data-i={i}>
        <button class="item" class:active={i === active} onmouseenter={() => (active = i)} onclick={() => choose(item)}>
          <span class="kind {item.kind}">{kindLabel}</span>
          {#if item.kind === 'command'}
            <span class="title">{item.cmd.label}</span>
            {#if item.cmd.hint}<kbd>{item.cmd.hint}</kbd>{/if}
          {:else if item.kind === 'note'}
            <span class="title">{item.name}</span>
            <span class="path">{folder(item.path)}</span>
          {:else}
            <span class="hit">
              <span class="title">{item.hit.title}</span>
              <span class="path">{item.hit.path.replace(/\.md$/i, '')}</span>
              <span class="snippet">
                {#each parts(item.hit.snippet) as p, j (j)}{#if p.mark}<mark>{p.text}</mark>{:else}{p.text}{/if}{/each}
              </span>
            </span>
          {/if}
        </button>
      </li>
    {:else}
      <li class="none">{q.length < 2 ? 'Type to search' : 'No matches'}</li>
    {/each}
  </ul>
  <footer><kbd>↑</kbd><kbd>↓</kbd> move · <kbd>Enter</kbd> open · <kbd>Esc</kbd> close</footer>
</div>

<style>
  .palette {
    padding: 0 0 8px;
  }
  input {
    width: calc(100% - 32px);
    margin: 4px 16px 8px;
    padding: 10px 12px;
    border: 1px solid var(--accent-dim);
    border-radius: 6px;
    outline: none;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 15px;
  }
  ul {
    max-height: min(60vh, 460px);
    overflow: auto;
    margin: 0;
    padding: 0 8px;
    list-style: none;
  }
  .item {
    display: flex;
    align-items: baseline;
    gap: 10px;
    width: 100%;
    padding: 7px 10px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: 13.5px;
    text-align: left;
    cursor: pointer;
  }
  .item.active {
    background: var(--active);
  }
  .kind {
    flex-shrink: 0;
    width: 58px;
    color: var(--muted);
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .kind.command {
    color: var(--link);
  }
  .kind.note {
    color: var(--accent);
  }
  .title {
    color: var(--fg-strong);
  }
  .path {
    overflow: hidden;
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .hit {
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 10px;
    min-width: 0;
  }
  .snippet {
    grid-column: 1 / -1;
    overflow: hidden;
    color: var(--muted);
    font-size: 12.5px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  mark {
    padding: 0 1px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--accent) 25%, transparent);
    color: var(--fg-strong);
  }
  kbd {
    margin-left: auto;
    padding: 0 5px;
    border: 1px solid var(--border);
    border-radius: 3px;
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 11px;
  }
  .none {
    padding: 12px 10px;
    color: var(--muted);
  }
  footer {
    padding: 8px 18px 0;
    color: var(--muted);
    font-size: 11.5px;
  }
  footer kbd {
    margin: 0 2px;
  }
</style>
