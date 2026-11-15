<script lang="ts">
  // The Summary's box table: one row per box with its owned times (from box
  // creation to the milestone). Clicking a name opens the box.
  import type { BoxRow } from '$lib/api';
  import { boxNotesPath } from '$lib/core/paths';
  import { DIFFICULTIES, OSES, PHASES } from '$lib/core/schema';

  interface Props {
    rows: BoxRow[];
    onopen: (path: string) => void;
  }
  let { rows, onopen }: Props = $props();

  const label = (choices: readonly { id: string; label: string }[], id: string) => choices.find((c) => c.id === id)?.label ?? id;
</script>

{#if rows.length === 0}
  <p class="muted">No boxes yet. Press Ctrl+Shift+B to start one.</p>
{:else}
  <table>
    <thead>
      <tr><th>Box</th><th>OS</th><th>Difficulty</th><th>Phase</th><th>User</th><th>Root</th><th></th></tr>
    </thead>
    <tbody>
      {#each rows as r (r.meta.name)}
        {@const m = r.meta}
        <tr>
          <td><button class="link" onclick={() => onopen(boxNotesPath(m.name))}>{m.name}</button></td>
          <td>{label(OSES, m.os)}</td>
          <td style:color="var(--diff-{m.difficulty}, inherit)">{label(DIFFICULTIES, m.difficulty)}</td>
          <td>{label(PHASES, m.phase)}</td>
          <td>{#if m.userOwned}<span class="ok">◆</span> {r.timeToUser ?? ''}{:else}<span class="muted">—</span>{/if}</td>
          <td>{#if m.rootOwned}<span class="ok">◆</span> {r.timeToRoot ?? ''}{:else}<span class="muted">—</span>{/if}</td>
          <td class="muted">{m.retired ? 'retired' : ''}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <p class="muted small">Times run from box creation to the owned milestone.</p>
{/if}

<style>
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    padding: 4px 8px;
    border-bottom: 1px solid var(--border);
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
    text-align: left;
  }
  td {
    padding: 5px 8px;
    border-bottom: 1px solid var(--border);
    font-variant-numeric: tabular-nums;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--fg-strong);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .link:hover {
    color: var(--accent);
  }
  .ok {
    color: var(--accent);
  }
  .muted {
    color: var(--muted);
  }
  .small {
    margin: 6px 0 0;
    font-size: 11.5px;
  }
</style>
