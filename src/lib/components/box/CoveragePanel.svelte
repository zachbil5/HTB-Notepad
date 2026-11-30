<script lang="ts">
  // "What haven't I tried?" at the top of the side panel (DESIGN §5.8): the
  // box's services with untouched playbook steps or no playbook at all, and
  // the phases so far, flagging ones passed with nothing tried. Box data
  // (service names) is shown as plain text only. The counting is in Rust
  // (playbook/coverage.rs); this lays it out and reports clicks.
  import type { Coverage, Tally } from '$lib/api';
  import { PHASES } from '$lib/core/schema';
  import { readFlag, writeFlag } from '$lib/state/storage';

  interface Props {
    coverage: Coverage;
    onopen: (path: string) => void;
  }
  let { coverage, onopen }: Props = $props();

  const KEY = 'coverage-open';
  let open = $state(readFlag(KEY, true));
  function toggle() {
    open = !open;
    writeFlag(KEY, open);
  }

  /** The service rows' expanded untried lists, by note path. */
  let expanded = $state<Record<string, boolean>>({});

  const phaseLabel = (id: string) => PHASES.find((p) => p.id === id)?.label ?? id;
  const noPlaybook = $derived(coverage.services.filter((s) => s.tally.playbooks === 0).length);
  const untried = $derived(
    coverage.services.reduce((n, s) => n + s.tally.untried.length, 0) + coverage.phases.reduce((n, p) => n + p.tally.untried.length, 0),
  );
  const skipped = $derived(coverage.phases.filter((p) => p.skipped).length);
  const summary = $derived(
    [
      untried ? `${untried} untried` : '',
      noPlaybook ? `${noPlaybook} without a playbook` : '',
      skipped ? `${skipped} phase${skipped === 1 ? '' : 's'} skipped` : '',
    ]
      .filter(Boolean)
      .join(' · ') || 'everything tried',
  );
  const count = (t: Tally) => `${t.untried.length} of ${t.steps} untried`;
</script>

<section class="coverage" aria-label="Coverage">
  <button class="head" aria-expanded={open} onclick={toggle}>
    <span class="caret">{open ? '▾' : '▸'}</span>
    <h2>Not tried yet</h2>
    <span class="sum">{summary}</span>
  </button>

  {#if open}
    {#if coverage.services.length === 0}
      <p class="muted">No services yet. Import a scan to see what's left to enumerate.</p>
    {:else}
      <h3>Services</h3>
      <ul>
        {#each coverage.services as s (s.path)}
          {@const isOpen = expanded[s.path]}
          <li>
            <div class="row">
              <button class="svc" title="Open {s.port}/{s.proto} note" onclick={() => onopen(s.path)}>
                {s.port}/{s.proto} <span class="name">{s.service || 'unknown'}</span>
              </button>
              {#if s.tally.playbooks === 0}
                <span class="flag">no playbook</span>
              {:else if s.tally.untried.length}
                <button class="count" aria-expanded={!!isOpen} onclick={() => (expanded[s.path] = !isOpen)}>{count(s.tally)}</button>
              {:else}
                <span class="done">all tried</span>
              {/if}
            </div>
            {#if isOpen && s.tally.playbooks}
              <ol>
                {#each s.tally.untried as u, i (i)}
                  <li>{u.ask} <small>{u.playbook}</small></li>
                {/each}
              </ol>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    <h3>Phases so far</h3>
    <ul>
      {#each coverage.phases as p (p.phase)}
        <li class="row">
          <span class="phase">{phaseLabel(p.phase)}{p.current ? ' (now)' : ''}</span>
          {#if p.tally.playbooks === 0}
            <span class="muted">no playbook</span>
          {:else if p.skipped}
            <span class="flag" title="You moved past this phase without marking any of its steps">skipped · {count(p.tally)}</span>
          {:else if p.tally.untried.length}
            <span class="muted">{count(p.tally)}</span>
          {:else}
            <span class="done">all tried</span>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .coverage {
    padding: 0 0 8px;
    border-bottom: 1px solid var(--border);
    font-size: 13px;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 6px;
    align-items: baseline;
    width: 100%;
    padding: 10px 14px 6px;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .caret {
    color: var(--muted);
    font-size: 11px;
  }
  h2 {
    margin: 0;
    color: var(--fg-strong);
    font-size: 13px;
    font-weight: 600;
  }
  /* Its own line under the title: the side panel is narrow. */
  .sum {
    flex-basis: 100%;
    padding-left: 17px;
    color: var(--muted);
    font-size: 11.5px;
  }
  h3 {
    margin: 6px 14px 4px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
  }
  ul {
    margin: 0;
    padding: 0 14px;
    list-style: none;
  }
  .row {
    display: flex;
    gap: 8px;
    align-items: baseline;
    justify-content: space-between;
    padding: 2px 0;
  }
  .svc,
  .count {
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    cursor: pointer;
  }
  .svc {
    overflow: hidden;
    color: var(--fg);
    text-align: left;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .svc:hover {
    color: var(--accent);
  }
  .name {
    color: var(--muted);
  }
  .count {
    color: var(--link);
    font-size: 12px;
    white-space: nowrap;
  }
  .count:hover {
    text-decoration: underline;
  }
  .flag {
    color: var(--accent);
    font-size: 12px;
    white-space: nowrap;
  }
  .done,
  .muted {
    color: var(--muted);
    font-size: 12px;
  }
  p.muted {
    margin: 0 14px;
  }
  ol {
    margin: 2px 0 6px;
    padding-left: 18px;
    color: var(--fg);
    font-size: 12.5px;
  }
  ol small {
    color: var(--muted);
  }
</style>
