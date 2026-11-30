<script lang="ts">
  // Tabs for a box's notes (notes, timeline, loot, retro), its Findings
  // view and its services.
  import type { BoxView } from '$lib/api';

  interface Props {
    box: BoxView;
    activePath: string | null;
    onopen: (path: string) => void;
    /** The Findings view is showing. */
    findingsOpen: boolean;
    onfindings: () => void;
  }

  let { box, activePath, onopen, findingsOpen, onfindings }: Props = $props();

  const tabs = $derived([
    { label: 'Notes', path: box.notes },
    { label: 'Timeline', path: box.timeline },
    { label: 'Loot', path: box.loot },
    ...(box.retro ? [{ label: 'Retro', path: box.retro }] : []),
  ]);
</script>

<nav class="tabs">
  {#each tabs as t (t.path)}
    <button class="tab" class:active={!findingsOpen && activePath === t.path} onclick={() => onopen(t.path)}>{t.label}</button>
  {/each}
  <button class="tab" class:active={findingsOpen} title="This box's report: what's wrong, how serious, which control" onclick={onfindings}>Findings</button>
  {#if box.services.length}<span class="sep" aria-hidden="true"></span>{/if}
  {#each box.services as s (s.path)}
    <button class="tab svc" class:active={!findingsOpen && activePath === s.path} title={s.banner || s.service} onclick={() => onopen(s.path)}>
      <span class="port">{s.port}</span>{s.service}
    </button>
  {/each}
</nav>

<style>
  .tabs {
    overflow-x: auto;
    display: flex;
    gap: 2px;
    margin-top: 10px;
  }
  .tab {
    padding: 6px 12px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .tab:hover {
    color: var(--fg);
  }
  .tab.active {
    border-bottom-color: var(--accent);
    color: var(--fg-strong);
  }
  .tab.svc {
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .port {
    margin-right: 5px;
    color: var(--code);
  }
  .sep {
    width: 1px;
    margin: 6px 6px;
    background: var(--border);
  }
</style>
