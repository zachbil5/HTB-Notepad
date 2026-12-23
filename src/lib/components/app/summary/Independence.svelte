<script lang="ts">
  // The independence metric in the Summary (docs/features.md#independence-metric): how many finished
  // ladder steps you solved without a hint, and hints revealed per box,
  // oldest box first, so a falling line means you need less help. All the
  // counting is in Rust (summary/independence.rs); this only lays it out.
  // One series, so one hue (the theme accent) and every value printed.
  import type { Independence } from '$lib/api';
  import { counted, noun } from '$lib/core/plural';

  interface Props {
    data: Independence;
  }
  let { data }: Props = $props();

  const finished = $derived(data.cold + data.hinted);
  const max = $derived(Math.max(1, ...data.boxes.map((b) => b.hints)));
</script>

<section>
  <h2>Independence <small>steps with hints you finished</small></h2>
  {#if data.boxes.length === 0}
    <p class="empty">Finish a playbook step that has hints, with or without revealing one, and your trend starts here.</p>
  {:else}
    <p class="totals">
      <span><b>{data.cold}</b> of {finished} solved cold{finished ? ` (${Math.round((data.cold / finished) * 100)}%)` : ''}</span>
      <span><b>{data.hinted}</b> needed hints</span>
      <span><b>{data.hints}</b> {noun(data.hints, 'hint')} revealed</span>
    </p>
    {#if data.boxes.length < 2}
      <p class="muted">The trend over time appears once two boxes have steps finished.</p>
    {:else}
    <h3>Hints revealed per box <small>oldest first</small></h3>
    <ol>
      {#each data.boxes as b (b.name)}
        <li title="{b.name}: {counted(b.hints, 'hint')} revealed · {b.cold} solved cold · {b.hinted} with hints">
          <span class="n">{b.hints}</span>
          <span class="col"><span class="fill" style:height="{(b.hints / max) * 100}%"></span></span>
          <span class="name">{b.name}</span>
        </li>
      {/each}
    </ol>
    {/if}
  {/if}
</section>

<style>
  section {
    margin-top: 20px;
  }
  h2,
  h3 {
    margin: 0 0 8px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
  }
  h3 {
    margin-top: 12px;
    font-size: 11px;
  }
  small {
    margin-left: 6px;
    font-weight: 400;
    letter-spacing: 0;
    text-transform: none;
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
  ol {
    display: flex;
    gap: 4px;
    align-items: flex-end;
    margin: 0;
    padding: 0 0 2px;
    overflow-x: auto;
    list-style: none;
  }
  li {
    display: flex;
    flex: 0 0 44px;
    flex-direction: column;
    align-items: center;
    gap: 3px;
  }
  .n {
    color: var(--fg-strong);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
  }
  .col {
    display: flex;
    align-items: flex-end;
    width: 14px;
    height: 80px;
    border-bottom: 1px solid var(--border);
  }
  .fill {
    display: block;
    width: 100%;
    min-height: 0;
    border-radius: 4px 4px 0 0;
    background: var(--accent);
  }
  .name {
    max-width: 44px;
    overflow: hidden;
    color: var(--muted);
    font-size: 10.5px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .empty,
  .muted {
    margin: 0;
    color: var(--muted);
  }
  .muted {
    margin-top: 8px;
  }
</style>
