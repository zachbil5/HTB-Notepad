<script lang="ts">
  // Retrospective lessons in the side panel (docs/features.md#lessons-into-playbooks): each list item
  // under "Playbook changes" with "+ Add to playbook", which drops it into a
  // playbook as a new last step or as a hint on one of its steps. Lessons
  // already in a playbook say where. Rust decides what's a lesson and what's
  // already added (playbook/promote.rs); this reports the choice.
  import type { Lessons } from '$lib/api';

  interface Props {
    lessons: Lessons;
    /** Resolves true once added. */
    onpromote: (text: string, playbook: string, step: string | null) => Promise<boolean>;
  }
  let { lessons, onpromote }: Props = $props();

  /** The lesson whose form is open, and its choices. */
  let open = $state<string | null>(null);
  let playbook = $state('');
  let step = $state('');
  let busy = $state(false);

  const target = $derived(lessons.playbooks.find((p) => p.id === playbook));
  const pending = $derived(lessons.lessons.filter((l) => !l.addedTo).length);

  function start(text: string) {
    open = open === text ? null : text;
    step = '';
  }

  async function add(text: string) {
    if (busy || !playbook) return;
    busy = true;
    if (await onpromote(text, playbook, step || null)) open = null;
    busy = false;
  }
</script>

<section class="lessons" aria-label="Lessons for your playbooks">
  <header>
    <h2>Lessons for your playbooks</h2>
    {#if lessons.lessons.length}<span class="sum">{pending} to add</span>{/if}
  </header>

  {#if lessons.lessons.length === 0}
    <p class="muted">
      Write each change as a list item under <code>## Playbook changes</code>, like <code>- Upload a test file to check the path</code>, and add it to a playbook from here.
    </p>
  {:else}
    <ul>
      {#each lessons.lessons as l (l.text)}
        <li>
          <p class="text">{l.text}</p>
          {#if l.addedTo}
            <span class="added">✓ In {l.addedTo}</span>
          {:else}
            <button class="link" aria-expanded={open === l.text} onclick={() => start(l.text)}>+ Add to playbook</button>
            {#if open === l.text}
              <div class="form">
                <label>
                  Playbook
                  <select bind:value={playbook} onchange={() => (step = '')}>
                    <option value="" disabled>Choose…</option>
                    {#each lessons.playbooks as p (p.id)}
                      <option value={p.id}>{p.title}</option>
                    {/each}
                  </select>
                </label>
                <label>
                  As
                  <select bind:value={step} disabled={!target}>
                    <option value="">a new step (at the end)</option>
                    {#each target?.steps.filter((s) => s.canHint) ?? [] as s (s.id)}
                      <option value={s.id}>a hint on: {s.ask}</option>
                    {/each}
                  </select>
                </label>
                <button class="primary" disabled={busy || !playbook} onclick={() => add(l.text)}>Add</button>
              </div>
            {/if}
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .lessons {
    padding: 0 14px 10px;
    border-bottom: 1px solid var(--border);
    font-size: 13px;
  }
  header {
    display: flex;
    gap: 8px;
    align-items: baseline;
    padding: 10px 0 6px;
  }
  h2 {
    flex: 1;
    margin: 0;
    color: var(--fg-strong);
    font-size: 13px;
    font-weight: 600;
  }
  .sum,
  .muted {
    color: var(--muted);
    font-size: 12px;
  }
  .muted {
    margin: 0;
    line-height: 1.5;
  }
  code {
    font-family: var(--font-mono);
    font-size: 11.5px;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    padding: 6px 0;
    border-top: 1px solid var(--border);
  }
  li:first-child {
    border-top: 0;
  }
  .text {
    margin: 0 0 3px;
    color: var(--fg);
    overflow-wrap: anywhere;
  }
  .added {
    color: var(--muted);
    font-size: 12px;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 6px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 3px;
    color: var(--muted);
    font-size: 11.5px;
  }
  select {
    width: 100%;
    padding: 5px 8px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
  }
  .primary {
    align-self: flex-end;
    padding: 5px 14px;
  }
</style>
