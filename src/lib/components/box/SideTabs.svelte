<script lang="ts" module>
  export interface SideTab {
    id: string;
    label: string;
    /** Shown as a badge when above zero. */
    count?: number;
    /** What the count means, for the tooltip. */
    hint?: string;
  }
</script>

<script lang="ts">
  // The side panel's tabs (docs/features.md#box-view): one section at a time instead of
  // a long stack. The parent decides which tabs exist and draws the active
  // one's content; this draws the tab strip and remembers the choice.
  import type { Snippet } from 'svelte';

  interface Props {
    tabs: SideTab[];
    active: string;
    onselect: (id: string) => void;
    children: Snippet;
  }
  let { tabs, active, onselect, children }: Props = $props();

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
    e.preventDefault();
    const at = tabs.findIndex((t) => t.id === active);
    const next = tabs[(at + (e.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length];
    onselect(next.id);
    (e.currentTarget as HTMLElement).querySelector<HTMLButtonElement>(`[data-tab="${next.id}"]`)?.focus();
  }
</script>

<div class="strip" role="tablist" aria-label="Side panel" tabindex="-1" {onkeydown}>
  {#each tabs as t (t.id)}
    <button
      role="tab"
      data-tab={t.id}
      aria-selected={active === t.id}
      tabindex={active === t.id ? 0 : -1}
      title={t.count && t.hint ? `${t.count} ${t.hint}` : undefined}
      onclick={() => onselect(t.id)}
    >
      {t.label}{#if t.count}<span class="count">{t.count}</span>{/if}
    </button>
  {/each}
</div>
<div class="body" role="tabpanel">
  {@render children()}
</div>

<style>
  .strip {
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    gap: 2px;
    padding: 6px 8px 0;
    border-bottom: 1px solid var(--border);
    background: var(--panel);
  }
  .strip:focus {
    outline: none;
  }
  button {
    display: flex;
    gap: 5px;
    align-items: center;
    padding: 6px 9px 7px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12.5px;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover {
    color: var(--fg);
  }
  button[aria-selected='true'] {
    border-bottom-color: var(--accent);
    color: var(--fg-strong);
    font-weight: 600;
  }
  .count {
    min-width: 18px;
    padding: 0 5px;
    border-radius: 8px;
    background: var(--hover);
    color: var(--muted);
    font-size: 11px;
    font-weight: 500;
    text-align: center;
  }
</style>
