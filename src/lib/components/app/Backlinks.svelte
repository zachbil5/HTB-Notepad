<script lang="ts">
  import type { Backlink } from '$lib/api';

  interface Props {
    links: Backlink[];
    onopen: (path: string) => void;
  }

  let { links, onopen }: Props = $props();

  /** "◆ Lame · notes", "◆ Lame · 80/tcp · http", or just the note title. */
  function label(l: Backlink): string {
    if (!l.boxName) return l.title;
    const file = l.path.split('/').pop()?.replace(/\.md$/i, '') ?? '';
    const what = l.title === l.boxName ? (file === 'box' ? 'notes' : file) : l.title;
    return `◆ ${l.boxName} · ${what}`;
  }

  const boxes = $derived(new Set(links.map((l) => l.boxName).filter(Boolean)).size);
</script>

<section class="backlinks">
  <h3>
    Linked from {links.length} note{links.length === 1 ? '' : 's'}{#if boxes}<span class="muted"
        >{` · ${boxes} box${boxes === 1 ? '' : 'es'}`}</span
      >{/if}
  </h3>
  <ul>
    {#each links as l (l.path)}
      <li>
        <button onclick={() => onopen(l.path)}>
          <span class="title">{label(l)}</span>
          <span class="line">{l.line}</span>
        </button>
      </li>
    {/each}
  </ul>
</section>

<style>
  .backlinks {
    padding: 10px 8px 12px;
    border-top: 1px solid var(--border);
  }
  h3 {
    margin: 0 6px 6px;
    color: var(--fg-strong);
    font-size: 12.5px;
    font-weight: 600;
  }
  .muted {
    color: var(--muted);
    font-weight: 400;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
    padding: 6px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    background: var(--hover);
  }
  .title {
    color: var(--accent);
    font-size: 12.5px;
  }
  .line {
    overflow: hidden;
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
