<script lang="ts">
  // The getting-started checklist above the Welcome page (docs/features.md#getting-started):
  // each item ticks itself off once the vault shows you did it, so it's a
  // map of the app that fills in as you learn it. Rust decides what's done
  // (getting_started.rs); this lays it out.
  import { onMount } from 'svelte';
  import { api, type Check } from '$lib/api';
  import { readFlag, writeFlag } from '$lib/state/storage';

  let checks = $state<Check[] | null>(null);
  /** Hidden by choice once everything is done; remembered. */
  let hidden = $state(readFlag('getting-started-hidden', false));

  onMount(async () => {
    try {
      checks = await api.gettingStarted();
    } catch {
      checks = null; // the page itself still shows
    }
  });

  const done = $derived(checks?.filter((c) => c.done).length ?? 0);
  const all = $derived(!!checks && done === checks.length);

  function hide() {
    hidden = true;
    writeFlag('getting-started-hidden', true);
  }
</script>

{#if checks && !(all && hidden)}
  <section class="start" aria-label="Getting started">
    <header>
      <h2>{all ? "You've tried everything" : 'Getting started'}</h2>
      <span class="count">{done} of {checks.length}</span>
      {#if all}<button class="link" onclick={hide}>Hide</button>{/if}
    </header>
    <div class="bar" aria-hidden="true"><span style:width="{(done / checks.length) * 100}%"></span></div>
    <ol>
      {#each checks as c (c.id)}
        <li class:done={c.done}>
          <span class="tick" aria-label={c.done ? 'done' : 'not yet'}>{c.done ? '✓' : '○'}</span>
          <span class="label">{c.label}</span>
          {#if !c.done}<span class="hint">{c.hint}</span>{/if}
        </li>
      {/each}
    </ol>
  </section>
{/if}

<style>
  .start {
    max-width: 720px;
    margin: 18px auto 0;
    padding: 14px 18px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--panel);
    font-size: 13px;
  }
  header {
    display: flex;
    gap: 10px;
    align-items: baseline;
  }
  h2 {
    flex: 1;
    margin: 0;
    color: var(--fg-strong);
    font-size: 15px;
  }
  .count {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .bar {
    height: 4px;
    margin: 10px 0 8px;
    overflow: hidden;
    border-radius: 2px;
    background: var(--hover);
  }
  .bar span {
    display: block;
    height: 100%;
    background: var(--accent);
    transition: width 0.4s ease;
  }
  ol {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 2px 18px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    gap: 8px;
    align-items: baseline;
    padding: 3px 0;
  }
  .tick {
    width: 14px;
    color: var(--muted);
  }
  .done .tick {
    color: var(--accent);
  }
  .label {
    color: var(--fg);
  }
  .done .label {
    color: var(--muted);
  }
  .hint {
    overflow: hidden;
    color: var(--muted);
    font-size: 11.5px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--link);
    font: inherit;
    cursor: pointer;
  }
</style>
