<script lang="ts">
  import type { Guide, PlaybookView, StepState, StepView } from '../api';
  import { copyText } from '../clipboard';

  interface Props {
    guide: Guide;
    phase: string;
    onstate: (step: StepView, state: StepState) => void;
    onfound: (step: StepView) => void;
    onsavecmd: (playbook: PlaybookView, step: StepView, cmd: string) => Promise<boolean>;
    onopenref: (id: string) => void;
    onopen: (path: string) => void;
    onseed: () => void;
  }

  let { guide, phase, onstate, onfound, onsavecmd, onopenref, onopen, onseed }: Props = $props();

  let open = $state<string | null>(null);
  let editing = $state<string | null>(null);
  let draft = $state('');
  let copied = $state<string | null>(null);

  const finished = (s: StepView) => s.state === 'done' || s.state === 'skipped';
  const progress = (p: PlaybookView) => p.steps.filter((s) => s.state !== 'todo').length;

  function toggle(s: StepView) {
    open = open === s.key ? null : s.key;
    editing = null;
  }

  function setState(s: StepView, st: StepState) {
    const next = s.state === st ? 'todo' : st;
    if (next === 'found') onfound(s);
    else onstate(s, next);
  }

  async function copy(s: StepView) {
    if (s.cmd && (await copyText(s.cmd.text))) {
      copied = s.key;
      setTimeout(() => copied === s.key && (copied = null), 1200);
    }
  }

  function startEdit(s: StepView) {
    editing = s.key;
    draft = s.template;
  }

  async function save(p: PlaybookView, s: StepView) {
    if (await onsavecmd(p, s, draft)) editing = null;
  }

  const stateIcon: Record<StepState, string> = { todo: '○', done: '✓', skipped: '–', found: '★' };
</script>

<aside class="panel" aria-label="Playbook">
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
    <section class="playbook">
      <div class="pb-head">
        <button class="pb-title" title="Open {p.path}" onclick={() => onopen(p.path)}>{p.title}</button>
        <span class="progress">{progress(p)}/{p.steps.length}</span>
      </div>
      <ol>
        {#each p.steps as s (s.key)}
          <li class="step {s.state}" class:finished={finished(s)}>
            <button class="ask" aria-expanded={open === s.key} onclick={() => toggle(s)}>
              <span class="icon" aria-label={s.state}>{stateIcon[s.state]}</span>
              <span>{s.ask}</span>
            </button>
            {#if open === s.key}
              <div class="body">
                {#if s.why}<p class="why">{s.why}</p>{/if}

                {#if s.learn.length}
                  <div class="learn">
                    {#each s.learn as r (r.id)}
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

                {#if editing === s.key}
                  <textarea bind:value={draft} rows="4" spellcheck="false" placeholder={'command using {{IP}} {{DOMAIN}} {{PORT}} {{LHOST}} {{WL_DIRS}} ...'}></textarea>
                  <div class="row">
                    <span class="muted small">Saved into {p.path}</span>
                    <button class="ghost" onclick={() => (editing = null)}>Cancel</button>
                    <button class="secondary" onclick={() => save(p, s)}>Save</button>
                  </div>
                {:else if s.cmd}
                  <div class="cmd">
                    <pre>{s.cmd.text}</pre>
                    <div class="cmd-actions">
                      <button class="secondary" onclick={() => copy(s)}>{copied === s.key ? 'Copied' : 'Copy'}</button>
                      <button class="ghost" onclick={() => startEdit(s)}>Edit</button>
                    </div>
                  </div>
                  {#if s.cmd.missing.length}
                    <p class="warn">Not set: {s.cmd.missing.map((m) => `{{${m}}}`).join(', ')}. Set it in the box variables or your profile.</p>
                  {/if}
                  {#if s.cmd.quoted.length}
                    <p class="note">Quoted for the shell: {s.cmd.quoted.join(', ')} (contains special characters).</p>
                  {/if}
                {:else}
                  <button class="ghost add" onclick={() => startEdit(s)}>+ Add the command you used</button>
                {/if}

                <div class="states">
                  <button class:on={s.state === 'done'} onclick={() => setState(s, 'done')}>✓ Done</button>
                  <button class:on={s.state === 'found'} onclick={() => setState(s, 'found')} title="Mark and log a finding">★ Found something</button>
                  <button class:on={s.state === 'skipped'} onclick={() => setState(s, 'skipped')}>– Skip</button>
                </div>
              </div>
            {/if}
          </li>
        {/each}
      </ol>
    </section>
  {/each}

  {#if guide.errors.length}
    <div class="errors">
      {#each guide.errors as e (e)}<p>{e}</p>{/each}
    </div>
  {/if}
</aside>

<style>
  .panel {
    width: 360px;
    flex-shrink: 0;
    overflow: auto;
    border-left: 1px solid var(--border);
    background: var(--panel);
    font-size: 13px;
  }
  header {
    position: sticky;
    top: 0;
    z-index: 1;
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
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: 11.5px;
  }
  .playbook {
    padding: 10px 8px 4px;
    border-bottom: 1px solid var(--border);
  }
  .pb-head {
    display: flex;
    align-items: center;
    padding: 0 6px 6px;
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
  .body {
    padding: 2px 6px 10px 28px;
  }
  .why {
    margin: 0 0 8px;
    color: var(--muted);
    line-height: 1.45;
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
    width: 100%;
    padding: 8px;
    border: 1px solid var(--accent-dim);
    border-radius: 6px;
    outline: none;
    resize: vertical;
    background: var(--bg);
    color: var(--fg);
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
  .ghost,
  .secondary {
    padding: 3px 10px;
    border-radius: 5px;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .ghost {
    border: 0;
    background: none;
    color: var(--muted);
  }
  .ghost:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .add {
    padding: 4px 0;
    color: var(--link);
  }
  .secondary {
    border: 1px solid var(--border);
    background: var(--panel);
    color: var(--fg);
  }
  .secondary:hover {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .primary {
    padding: 6px 14px;
    border: 1px solid var(--accent);
    border-radius: 5px;
    background: var(--accent);
    color: var(--bg);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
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
