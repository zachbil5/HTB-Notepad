<script lang="ts">
  // The phase stepper: phases are what you're working on; User and Root are
  // milestones you tick, each placed after the phase it closes.
  import type { BoxMeta, BoxPatch } from '$lib/api';
  import { PHASES, type Milestone, type Phase } from '$lib/core/schema';

  interface Props {
    meta: BoxMeta;
    onupdate: (patch: BoxPatch) => void;
  }

  let { meta, onupdate }: Props = $props();

  type Step = { kind: 'phase'; id: Phase; label: string } | { kind: 'milestone'; id: Milestone; label: string };

  const steps: Step[] = PHASES.flatMap((p): Step[] => [
    { kind: 'phase', id: p.id, label: p.label },
    ...('milestone' in p ? [{ kind: 'milestone' as const, id: p.milestone.id, label: p.milestone.label }] : []),
  ]);
  const order: Phase[] = PHASES.map((p) => p.id);
  const current = $derived(order.indexOf(meta.phase));

  const owned = (id: Milestone) => (id === 'user' ? meta.userOwned : meta.rootOwned);
  const when = (iso: string | null) => (iso ? new Date(iso).toLocaleString() : '');
</script>

<ol class="stepper" aria-label="Progress">
  {#each steps as s (s.id)}
    {#if s.kind === 'phase'}
      {@const idx = order.indexOf(s.id)}
      <li>
        <button
          class="step"
          class:done={idx < current}
          class:current={idx === current}
          aria-current={idx === current ? 'step' : undefined}
          onclick={() => onupdate({ phase: s.id })}
        >
          {s.label}
        </button>
      </li>
    {:else}
      {@const o = owned(s.id)}
      <li>
        <button
          class="milestone"
          class:owned={!!o}
          title={o ? `${s.label} owned ${when(o)} (click to unmark)` : `Mark ${s.label.toLowerCase()} as owned`}
          aria-pressed={!!o}
          onclick={() => onupdate(s.id === 'user' ? { userOwned: !o } : { rootOwned: !o })}
        >
          <span class="flag">{o ? '◆' : '◇'}</span>{s.label}
        </button>
      </li>
    {/if}
  {/each}
</ol>

<style>
  .stepper {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin: 12px 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
  }
  li + li::before {
    content: '';
    width: 12px;
    height: 1px;
    margin-right: 4px;
    background: var(--border);
  }
  .step,
  .milestone {
    padding: 3px 10px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .step:hover,
  .milestone:hover {
    color: var(--fg);
  }
  .step.done {
    color: var(--fg);
    border-color: var(--accent-dim);
  }
  .step.current {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }
  .milestone {
    border-style: dashed;
  }
  .milestone .flag {
    margin-right: 4px;
  }
  .milestone.owned {
    border-style: solid;
    border-color: var(--accent);
    color: var(--accent);
  }
</style>
