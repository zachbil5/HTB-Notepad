<script lang="ts" module>
  /** What a row's hover icons ask for; App decides what each one does. */
  export type EntryAction = 'info' | 'properties' | 'delete';
</script>

<script lang="ts">
  // One level of the vault tree (recursive). Rows only report intent: opening,
  // selecting a folder, or a hover action. Which rows get which actions comes
  // from core/paths (the fixed layout and box.md can't be deleted).
  import type { SvelteSet } from 'svelte/reactivity';
  import type { Entry } from '$lib/api';
  import { canDelete } from '$lib/core/paths';
  import Icon from '$lib/components/common/Icon.svelte';
  import Self from './FileTree.svelte';

  interface Props {
    entries: Entry[];
    depth?: number;
    expanded: SvelteSet<string>;
    activePath: string | null;
    targetDir: string;
    onopen: (path: string) => void;
    onselectdir: (path: string, isBox: boolean) => void;
    onaction: (action: EntryAction, entry: Entry) => void;
  }

  let { entries, depth = 0, expanded, activePath, targetDir, onopen, onselectdir, onaction }: Props = $props();

  const label = (e: Entry) => (e.kind === 'dir' ? e.name : e.name.replace(/\.md$/i, ''));
</script>

<ul>
  {#each entries as e (e.path)}
    {@const isBox = e.kind === 'dir' && e.isBox}
    <li>
      <div
        class="item"
        class:active={e.kind === 'file' && activePath === e.path}
        class:target={e.kind === 'dir' && targetDir === e.path}
      >
        {#if e.kind === 'dir'}
          <button
            class="row"
            class:box={isBox}
            style:padding-left="{8 + depth * 14}px"
            aria-expanded={expanded.has(e.path)}
            title={targetDir === e.path ? 'Selected: new notes and folders go here' : isBox ? 'Box workspace' : undefined}
            onclick={() => onselectdir(e.path, isBox)}
          >
            <span class="chev" class:open={expanded.has(e.path)}>▸</span>
            {#if isBox}<span class="box-icon" aria-hidden="true">◆</span>{/if}
            <span class="name">{e.name}</span>
          </button>
        {:else}
          <button
            class="row file"
            style:padding-left="{24 + depth * 14}px"
            aria-current={activePath === e.path ? 'page' : undefined}
            onclick={() => onopen(e.path)}
          >
            <span class="name">{label(e)}</span>
          </button>
        {/if}
        {#if canDelete(e.path)}
          <!-- Hidden until the row is hovered or has focus; the name gives way. -->
          <span class="acts">
            {#if isBox}
              <button title="What this box used" aria-label="Info about {e.name}" onclick={() => onaction('info', e)}>
                <Icon name="info" size={13} />
              </button>
              <button title="Box properties" aria-label="Properties of {e.name}" onclick={() => onaction('properties', e)}>
                <Icon name="sliders" size={13} />
              </button>
            {/if}
            <button class="del" title="Delete" aria-label="Delete {label(e)}" onclick={() => onaction('delete', e)}>
              <Icon name="trash" size={13} />
            </button>
          </span>
        {/if}
      </div>
      {#if e.kind === 'dir' && expanded.has(e.path)}
        <Self entries={e.children} depth={depth + 1} {expanded} {activePath} {targetDir} {onopen} {onselectdir} {onaction} />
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
  .item {
    display: flex;
    align-items: center;
    border-radius: 4px;
  }
  .item:hover,
  .item:focus-within {
    background: var(--hover);
  }
  /* Two different things, two greens (docs/features.md#sidebar): the open note is filled
     with a bright edge; the selected folder (where new notes go) only has a
     darker edge. */
  .item.active {
    background: var(--active);
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .item.target {
    box-shadow: inset 2px 0 0 var(--accent-dim);
  }
  .row {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 6px;
    min-width: 0;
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
  .row:focus-visible {
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }
  .row.file {
    color: var(--muted);
  }
  .item.active .row {
    color: var(--fg-strong);
  }
  .item.target .row {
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
  .acts {
    display: flex;
    flex-shrink: 0;
    gap: 1px;
    max-width: 0;
    overflow: hidden;
    opacity: 0;
    transition:
      max-width 120ms ease-out,
      opacity 120ms ease-out;
  }
  .item:hover .acts,
  .item:focus-within .acts {
    max-width: 80px;
    padding-right: 3px;
    opacity: 1;
  }
  .acts button {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .acts button:hover,
  .acts button:focus-visible {
    background: var(--bg);
    color: var(--accent);
    outline: none;
  }
  .acts button.del:hover,
  .acts button.del:focus-visible {
    color: var(--danger);
  }
  @media (prefers-reduced-motion: reduce) {
    .acts {
      transition: none;
    }
  }
</style>
