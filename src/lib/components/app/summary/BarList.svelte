<script lang="ts" module>
  export interface Bar {
    key: string;
    label: string;
    count: number;
    /** Shown after the label, muted (e.g. which playbook a step is from). */
    sub?: string;
    /** Rows with a target open it when clicked. */
    path?: string;
  }
</script>

<script lang="ts">
  // A ranked or fixed-order list of counts, one bar per row in the theme's
  // accent (one series, so one hue and no legend). The count is always
  // printed, so nothing is read from colour or length alone.
  import { counted } from '$lib/core/plural';
  interface Props {
    items: Bar[];
    /** Unit for the tooltip, e.g. "box" → "3 boxes". */
    unit: string;
    /** Its plural when not just unit + "s". */
    units?: string;
    empty: string;
    onopen?: (path: string) => void;
  }
  let { items, unit, units, empty, onopen }: Props = $props();

  const max = $derived(Math.max(1, ...items.map((i) => i.count)));
</script>

{#if items.length === 0}
  <p class="empty">{empty}</p>
{:else}
  <ul>
    {#each items as i (i.key)}
      <li title="{i.label}{i.sub ? ` (${i.sub})` : ''}: {counted(i.count, unit, units)}">
        {#if i.path && onopen}
          <button class="label link" onclick={() => onopen(i.path!)}>{i.label}{#if i.sub}<small>{i.sub}</small>{/if}</button>
        {:else}
          <span class="label">{i.label}{#if i.sub}<small>{i.sub}</small>{/if}</span>
        {/if}
        <span class="track"><span class="fill" style:width="{(i.count / max) * 100}%"></span></span>
        <span class="n">{i.count}</span>
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(60px, 40%) 2.5em;
    gap: 10px;
    align-items: center;
    padding: 3px 0;
  }
  .label {
    overflow: hidden;
    color: var(--fg);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .label small {
    margin-left: 6px;
    color: var(--muted);
    font-size: 11.5px;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .link:hover {
    color: var(--accent);
  }
  .track {
    height: 8px;
    overflow: hidden;
    border-radius: 4px;
    background: var(--hover);
  }
  .fill {
    display: block;
    height: 100%;
    border-radius: 4px;
    background: var(--accent);
  }
  .n {
    color: var(--fg-strong);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .empty {
    margin: 0;
    color: var(--muted);
  }
</style>
