<script lang="ts" module>
  export interface MenuItem {
    label: string;
    title?: string;
    /** Shown in the danger colour; the action itself still asks first. */
    danger?: boolean;
    run: () => void;
  }
</script>

<script lang="ts">
  // A "⋯" button that opens a short list of less-used actions, so the
  // common ones stay visible without crowding. Closes on Esc, on a click
  // outside, or once an item is chosen; arrow keys move between items.
  import { tick } from 'svelte';

  interface Props {
    items: MenuItem[];
    /** The button's accessible name, e.g. "More box actions". */
    label: string;
  }
  let { items, label }: Props = $props();

  let open = $state(false);
  let root: HTMLDivElement;
  let list = $state<HTMLDivElement>();

  async function toggle() {
    open = !open;
    if (open) {
      await tick();
      list?.querySelector<HTMLButtonElement>('button')?.focus();
    }
  }

  function choose(item: MenuItem) {
    open = false;
    item.run();
  }

  function onkeydown(e: KeyboardEvent) {
    if (!open) return;
    const buttons = [...(list?.querySelectorAll<HTMLButtonElement>('button') ?? [])];
    const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      open = false;
      root.querySelector<HTMLButtonElement>('.trigger')?.focus();
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const next = (at + (e.key === 'ArrowDown' ? 1 : -1) + buttons.length) % buttons.length;
      buttons[next]?.focus();
    }
  }

  function onwindowclick(e: MouseEvent) {
    if (open && !root.contains(e.target as Node)) open = false;
  }
</script>

<svelte:window onclick={onwindowclick} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="menu" bind:this={root} {onkeydown}>
  <button class="trigger" aria-label={label} title={label} aria-haspopup="menu" aria-expanded={open} onclick={toggle}>⋯</button>
  {#if open}
    <div class="list" role="menu" bind:this={list}>
      {#each items as item (item.label)}
        <button role="menuitem" class:danger={item.danger} title={item.title} onclick={() => choose(item)}>{item.label}</button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .menu {
    position: relative;
  }
  .trigger {
    padding: 4px 10px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 14px;
    line-height: 1;
    cursor: pointer;
  }
  .trigger:hover,
  .trigger[aria-expanded='true'] {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .list {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    z-index: 20;
    display: flex;
    flex-direction: column;
    min-width: 190px;
    padding: 4px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35);
  }
  .list button {
    padding: 6px 10px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  .list button:hover,
  .list button:focus-visible {
    outline: none;
    background: var(--hover);
  }
  .list button.danger {
    color: var(--danger);
  }
</style>
