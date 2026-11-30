<script lang="ts">
  // The playbook guide in the side panel: the playbooks that match the open
  // note, each a list of question steps. Only the playbook you're in is
  // expanded; the others show their title and progress until you open them.
  // A step's details are in PlaybookStep.
  import type { Guide, PlaybookView, StepState, StepView } from '$lib/api';
  import PlaybookStep from './PlaybookStep.svelte';

  interface Props {
    guide: Guide;
    phase: string;
    onstate: (step: StepView, state: StepState) => void;
    onfound: (step: StepView) => void;
    onreport: (playbook: PlaybookView, step: StepView) => void;
    onsavecmd: (playbook: PlaybookView, step: StepView, cmd: string) => Promise<boolean>;
    onhint: (step: StepView) => void;
    onopenref: (id: string) => void;
    onopen: (path: string) => void;
    onseed: () => void;
  }

  let { guide, phase, onstate, onfound, onreport, onsavecmd, onhint, onopenref, onopen, onseed }: Props = $props();

  /** The expanded step (one at a time). */
  let open = $state<string | null>(null);

  const finished = (s: StepView) => s.state === 'done' || s.state === 'skipped';
  const progress = (p: PlaybookView) => p.steps.filter((s) => s.state !== 'todo').length;

  function toggle(s: StepView) {
    open = open === s.key ? null : s.key;
  }

  /** Playbooks opened or closed by hand on this note; the rest follow `current`. */
  let manual = $state<Record<string, boolean>>({});
  $effect(() => {
    void guide.stateNote;
    manual = {};
  });
  /** The playbook you're in: the open step's, else one you've started and
   *  not finished, else the first with steps to do. */
  const todo = (p: PlaybookView) => p.steps.some((s) => s.state === 'todo');
  const current = $derived(
    guide.playbooks.find((p) => p.steps.some((s) => s.key === open))?.id ??
      guide.playbooks.find((p) => todo(p) && progress(p) > 0)?.id ??
      guide.playbooks.find(todo)?.id ??
      guide.playbooks[0]?.id,
  );
  const expanded = (p: PlaybookView) => manual[p.id] ?? (guide.playbooks.length === 1 || p.id === current);

  const stateIcon: Record<StepState, string> = { todo: '○', done: '✓', skipped: '–', found: '★' };
</script>

<div class="panel" aria-label="Playbook">
  <header>
    <h2>{guide.context === 'service' && guide.service ? `${guide.service.port}/${guide.service.proto} · ${guide.service.service}` : `Phase: ${phase}`}</h2>
  </header>

  {#if !guide.installed}
    <div class="empty">
      <p>No playbooks in this vault yet.</p>
      <p class="muted">The starter set contains questions and reference links only. You add your own commands as you go.</p>
      <button class="primary" onclick={onseed}>Add starter playbooks</button>
    </div>
  {:else if guide.playbooks.length === 0}
    <div class="empty">
      <p class="muted">
        {guide.context === 'service'
          ? 'No playbook matches this service. Add its name or port to a playbook in playbooks/.'
          : 'No playbook for this phase. Phase playbooks use `phases:` in their frontmatter.'}
      </p>
    </div>
  {/if}

  {#each guide.playbooks as p (p.id)}
    {@const isOpen = expanded(p)}
    <section class="playbook" class:collapsed={!isOpen}>
      <div class="pb-head">
        <button class="chev" aria-expanded={isOpen} aria-label="{isOpen ? 'Collapse' : 'Expand'} {p.title}" onclick={() => (manual[p.id] = !isOpen)}>
          {isOpen ? '▾' : '▸'}
        </button>
        <button class="pb-title" title="Open {p.path}" onclick={() => onopen(p.path)}>{p.title}</button>
        <span class="progress">{progress(p)}/{p.steps.length}</span>
      </div>
      <div class="bar" aria-hidden="true"><span style:width="{(progress(p) / Math.max(1, p.steps.length)) * 100}%"></span></div>
      {#if isOpen}
      <ol>
        {#each p.steps as s (s.key)}
          <li class="step {s.state}" class:finished={finished(s)}>
            <button class="ask" aria-expanded={open === s.key} onclick={() => toggle(s)}>
              <span class="icon" aria-label={s.state}>{stateIcon[s.state]}</span>
              <span>{s.ask}</span>
            </button>
            {#if open === s.key}
              <PlaybookStep step={s} playbook={p} {onstate} {onfound} {onreport} {onsavecmd} {onhint} {onopenref} />
            {/if}
          </li>
        {/each}
      </ol>
      {/if}
    </section>
  {/each}

  {#if guide.errors.length}
    <div class="errors">
      {#each guide.errors as e (e)}<p>{e}</p>{/each}
    </div>
  {/if}
</div>

<style>
  .primary {
    padding: 6px 14px;
  }
  .panel {
    font-size: 13px;
  }
  header {
    padding: 10px 14px;
    border-bottom: 1px solid var(--border);
    background: var(--panel);
  }
  h2 {
    margin: 0;
    color: var(--fg-strong);
    font-size: 13px;
    font-weight: 600;
  }
  .empty {
    padding: 16px 14px;
  }
  .empty p {
    margin: 0 0 10px;
  }
  .playbook {
    padding: 10px 8px 4px;
    border-bottom: 1px solid var(--border);
  }
  .pb-head {
    display: flex;
    gap: 4px;
    align-items: center;
    padding: 0 6px 4px 0;
  }
  .chev {
    width: 20px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .chev:hover {
    color: var(--fg);
  }
  .bar {
    height: 3px;
    margin: 0 6px 8px 24px;
    overflow: hidden;
    border-radius: 2px;
    background: var(--hover);
  }
  .bar span {
    display: block;
    height: 100%;
    background: var(--accent);
  }
  .collapsed .bar {
    margin-bottom: 4px;
  }
  .pb-title {
    flex: 1;
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent);
    font: inherit;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  .pb-title:hover {
    text-decoration: underline;
  }
  .progress {
    color: var(--muted);
    font-size: 11.5px;
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .ask {
    display: flex;
    gap: 8px;
    width: 100%;
    padding: 6px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--fg);
    font: inherit;
    line-height: 1.4;
    text-align: left;
    cursor: pointer;
  }
  .ask:hover {
    background: var(--hover);
  }
  .finished .ask {
    color: var(--muted);
  }
  .icon {
    flex-shrink: 0;
    width: 14px;
    color: var(--muted);
    text-align: center;
  }
  .done .icon,
  .found .icon {
    color: var(--accent);
  }
  .errors {
    padding: 10px 14px;
    color: var(--danger);
    font-size: 12px;
  }
  .errors p {
    margin: 0 0 4px;
  }
</style>
