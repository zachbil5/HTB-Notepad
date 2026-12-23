<script lang="ts">
  // One expanded playbook step: why it matters, reference links, the hint
  // ladder, your saved command (copy or edit), and its state. Mounted only
  // while the step is open, so an unsaved edit is dropped when you collapse
  // it. Which hints and whether the command show is decided in Rust
  // (docs/features.md#hint-ladder); this only lays out what it was sent.
  import type { PlaybookView, StepState, StepView } from '$lib/api';
  import { createCopier } from '$lib/util/copier.svelte';

  interface Props {
    step: StepView;
    playbook: PlaybookView;
    onstate: (step: StepView, state: StepState) => void;
    onfound: (step: StepView) => void;
    /** Open the box's report with a finding prefilled from this step. */
    onreport: (playbook: PlaybookView, step: StepView) => void;
    onsavecmd: (playbook: PlaybookView, step: StepView, cmd: string) => Promise<boolean>;
    onhint: (step: StepView) => void;
    onopenref: (id: string) => void;
  }

  let { step, playbook, onstate, onfound, onreport, onsavecmd, onhint, onopenref }: Props = $props();

  /** What each rung is, in ladder order; the command is always the last. */
  const RUNGS = ['Ask yourself', 'Direction', 'Concept and tool'];
  const todo = $derived(step.state === 'todo');
  const nextRung = $derived(step.hintsRevealed + 1);
  const canReveal = $derived(todo && step.hintRungs > 0 && step.hintsRevealed < step.hintRungs);
  const nextIsCmd = $derived(step.cmdHidden && nextRung === step.hintRungs);

  let editing = $state(false);
  let draft = $state('');
  const copier = createCopier();

  /** Clicking the active state again goes back to todo; "found" also opens the log. */
  function setState(state: StepState) {
    const next = step.state === state ? 'todo' : state;
    if (next === 'found') onfound(step);
    else onstate(step, next);
  }

  function startEdit() {
    draft = step.template;
    editing = true;
  }

  async function save() {
    if (await onsavecmd(playbook, step, draft)) editing = false;
  }
</script>

<div class="body">
  {#if step.why}<p class="why">{step.why}</p>{/if}

  {#if step.learn.length}
    <div class="learn">
      {#each step.learn as r (r.id)}
        {#if r.known && r.available}
          <button class="ref" onclick={() => onopenref(r.id)}>{r.title} ↗</button>
        {:else if r.known}
          <span class="ref off" title="Writeups are only offered for boxes marked retired (HTB rules)">{r.title} · retired only</span>
        {:else}
          <span class="ref off" title="Unknown reference id">{r.id}</span>
        {/if}
      {/each}
    </div>
  {/if}

  {#if step.hintRungs > 0}
    <div class="hints">
      {#each step.hints as h, i (i)}
        <p class="hint"><span class="rung">{RUNGS[i] ?? `Hint ${i + 1}`}</span>{h}</p>
      {/each}
      {#if canReveal}
        <button class="ghost reveal" onclick={() => onhint(step)} title="Try first: each hint you reveal is counted">
          {nextIsCmd ? 'Stuck? Show your command (last rung)' : `Stuck? Show hint ${nextRung} of ${step.hintRungs}`}
        </button>
      {:else if !todo}
        <p class="tally">{step.hintsRevealed ? `Needed ${step.hintsRevealed} of ${step.hintRungs} hints` : 'Solved without hints'}</p>
      {/if}
    </div>
  {/if}

  {#if step.cmdHidden}
    <!-- your command is the next locked rung -->
  {:else if editing}
    <textarea bind:value={draft} rows="4" spellcheck="false" placeholder={'command using {{IP}} {{DOMAIN}} {{PORT}} {{LHOST}} {{WL_DIRS}} ...'}></textarea>
    <div class="row">
      <span class="muted small">Saved into {playbook.path}</span>
      <button class="ghost" onclick={() => (editing = false)}>Cancel</button>
      <button class="secondary" onclick={save}>Save</button>
    </div>
  {:else if step.cmd}
    <div class="cmd">
      <pre>{step.cmd.text}</pre>
      <div class="cmd-actions">
        <button class="secondary" onclick={() => copier.copy(step.key, step.cmd!.text)}>{copier.is(step.key) ? 'Copied' : 'Copy'}</button>
        <button class="ghost" onclick={startEdit}>Edit</button>
      </div>
    </div>
    {#if step.cmd.missing.length}
      <p class="warn">Not set: {step.cmd.missing.map((m) => `{{${m}}}`).join(', ')}. Set it in the box variables or your profile.</p>
    {/if}
    {#if step.cmd.quoted.length}
      <p class="note">Quoted for the shell: {step.cmd.quoted.join(', ')} (contains special characters).</p>
    {/if}
  {:else}
    <button class="ghost add" onclick={startEdit}>+ Add the command you used</button>
  {/if}

  <div class="states">
    <button class:on={step.state === 'done'} onclick={() => setState('done')}>✓ Done</button>
    <button class:on={step.state === 'found'} onclick={() => setState('found')} title="Mark it and log a lead">★ Found something</button>
    <button class:on={step.state === 'skipped'} onclick={() => setState('skipped')}>– Skip</button>
  </div>
  {#if step.state === 'found'}
    <button class="report" onclick={() => onreport(playbook, step)}>Report as a finding →</button>
  {/if}
</div>

<style>
  .report {
    margin-top: 6px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .report:hover {
    text-decoration: underline;
  }
  /* Step buttons are small; the panel background shows through. */
  .ghost,
  .secondary {
    padding: 3px 10px;
    font-size: 12px;
  }
  .secondary {
    background: var(--panel);
  }
  .body {
    padding: 2px 6px 10px 28px;
  }
  .why {
    margin: 0 0 8px;
    color: var(--muted);
    line-height: 1.45;
  }
  .small {
    font-size: 11.5px;
  }
  .learn {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 8px;
  }
  .ref {
    padding: 2px 8px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: none;
    color: var(--link);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
  }
  .ref:hover {
    border-color: var(--link);
  }
  .ref.off {
    color: var(--muted);
    cursor: default;
  }
  .cmd {
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
  }
  pre {
    margin: 0;
    padding: 8px 10px;
    overflow-x: auto;
    color: var(--code);
    font-family: var(--font-mono);
    font-size: 11.5px;
    white-space: pre-wrap;
    word-break: break-all;
  }
  .cmd-actions {
    display: flex;
    gap: 4px;
    padding: 0 6px 6px;
  }
  textarea {
    padding: 8px;
    border-color: var(--accent-dim);
    font-family: var(--font-mono);
    font-size: 11.5px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: 4px;
  }
  .row .small {
    flex: 1;
  }
  .warn {
    margin: 6px 0 0;
    color: var(--code);
    font-size: 11.5px;
  }
  .note {
    margin: 6px 0 0;
    color: var(--muted);
    font-size: 11.5px;
  }
  .states {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 10px;
  }
  .states button {
    padding: 3px 8px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
  }
  .states button:hover {
    color: var(--fg);
  }
  .states button.on {
    border-color: var(--accent);
    color: var(--accent);
  }
  .hints {
    margin-bottom: 8px;
  }
  .hint {
    margin: 0 0 6px;
    padding: 6px 8px;
    border-left: 2px solid var(--accent-dim);
    background: var(--bg);
    line-height: 1.45;
  }
  .rung {
    display: block;
    color: var(--muted);
    font-size: 10.5px;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .reveal {
    padding: 2px 0;
    color: var(--link);
  }
  .tally {
    margin: 0;
    color: var(--muted);
    font-size: 11.5px;
  }
  .add {
    padding: 4px 0;
    color: var(--link);
  }
</style>
