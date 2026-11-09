<script lang="ts">
  import type { SvelteSet } from 'svelte/reactivity';
  import type { Entry } from '$lib/api';
  import Self from './FileTree.svelte';

  interface Props {
    entries: Entry[];
    depth?: number;
    expanded: SvelteSet<string>;
    activePath: string | null;
    targetDir: string;
    onopen: (path: string) => void;
    onselectdir: (path: string, isBox: boolean) => void;
  }

  let { entries, depth = 0, expanded, activePath, targetDir, onopen, onselectdir }: Props = $props();
</script>

<ul>
  {#each entries as e (e.path)}
    <li>
      {#if e.kind === 'dir'}
        <button
          class="row"
          class:target={targetDir === e.path}
          style:padding-left="{8 + depth * 14}px"
          aria-expanded={expanded.has(e.path)}
          class:box={e.isBox}
          title={e.isBox ? 'Box workspace' : undefined}
          onclick={() => onselectdir(e.path, e.isBox)}
        >
          <span class="chev" class:open={expanded.has(e.path)}>▸</span>
          {#if e.isBox}<span class="box-icon" aria-hidden="true">◆</span>{/if}
          <span class="name">{e.name}</span>
        </button>
        {#if expanded.has(e.path)}
          <Self entries={e.children} depth={depth + 1} {expanded} {activePath} {targetDir} {onopen} {onselectdir} />
        {/if}
      {:else}
        <button
          class="row file"
          class:active={activePath === e.path}
          style:padding-left="{24 + depth * 14}px"
          onclick={() => onopen(e.path)}
        >
          <span class="name">{e.name.replace(/\.md$/i, '')}</span>
        </button>
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 3px 8px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: 13.5px;
    text-align: left;
    cursor: pointer;
  }
  .row:hover {
    background: var(--hover);
  }
  .row:focus-visible {
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }
  .row.file {
    color: var(--muted);
  }
  .row.active {
    background: var(--active);
    color: var(--fg-strong);
  }
  .row.target {
    color: var(--accent);
  }
  .row.box {
    font-weight: 600;
  }
  .box-icon {
    color: var(--accent);
    font-size: 10px;
  }
  .chev {
    display: inline-block;
    width: 10px;
    font-size: 10px;
    transition: transform 80ms ease-out;
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
