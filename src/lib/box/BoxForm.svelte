<script lang="ts" module>
  import type { NewBox } from '../api';
  export type BoxFormValues = NewBox & { retired: boolean };
</script>

<script lang="ts">
  import type { BoxMeta, Difficulty, Os, Profile } from '../api';

  interface Props {
    mode: 'new' | 'edit';
    initial?: BoxMeta;
    /** Resolves to an error message to show, or null on success. */
    onsubmit: (values: BoxFormValues) => Promise<string | null>;
    oncancel: () => void;
  }

  let { mode, initial, onsubmit, oncancel }: Props = $props();

  // Snapshot the initial values once; the form owns its state afterwards.
  function start() {
    return {
      name: initial?.name ?? '',
      ip: initial?.ip ?? '',
      domain: initial?.domain ?? '',
      hosts: (initial?.hosts ?? []).join(' '),
      os: initial?.os ?? ('linux' as Os),
      difficulty: initial?.difficulty ?? ('easy' as Difficulty),
      profile: initial?.profile ?? ('parrot' as Profile),
      retired: initial?.retired ?? false,
      vars: Object.entries(initial?.vars ?? {}).map(([k, v]) => ({ k, v })),
    };
  }
  const init = start();

  let name = $state(init.name);
  let ip = $state(init.ip);
  let domain = $state(init.domain);
  let domainTouched = $state(init.domain !== '');
  let hosts = $state(init.hosts);
  let os = $state(init.os);
  let difficulty = $state(init.difficulty);
  let profile = $state(init.profile);
  let retired = $state(init.retired);
  let vars = $state(init.vars);
  let error = $state<string | null>(null);
  let busy = $state(false);

  // Suggest <name>.htb until the user types their own domain.
  $effect(() => {
    if (mode === 'new' && !domainTouched) {
      const n = name.trim().toLowerCase().replace(/[^a-z0-9-]+/g, '-');
      domain = n ? `${n}.htb` : '';
    }
  });

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    busy = true;
    error = await onsubmit({
      name: name.trim(),
      ip: ip.trim(),
      domain: domain.trim(),
      hosts: hosts.split(/[\s,]+/).filter(Boolean),
      os,
      difficulty,
      profile,
      retired,
      vars: Object.fromEntries(vars.filter((r) => r.k.trim()).map((r) => [r.k.trim().toUpperCase(), r.v])),
    });
    busy = false;
  }
</script>

<form onsubmit={submit}>
  <div class="grid">
    {#if mode === 'new'}
      <label class="wide">
        <span>Box name</span>
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:value={name} required maxlength="64" placeholder="Lame" spellcheck="false" autofocus />
      </label>
    {/if}
    <label>
      <span>Target IP</span>
      <input bind:value={ip} placeholder="10.10.10.3" spellcheck="false" inputmode="decimal" />
    </label>
    <label>
      <span>Domain</span>
      <input bind:value={domain} oninput={() => (domainTouched = true)} placeholder="lame.htb" spellcheck="false" />
    </label>
    <label class="wide">
      <span>Extra hosts / vhosts <small>(space separated)</small></span>
      <input bind:value={hosts} placeholder="dev.lame.htb admin.lame.htb" spellcheck="false" />
    </label>
    <label>
      <span>OS</span>
      <select bind:value={os}>
        <option value="linux">Linux</option>
        <option value="windows">Windows</option>
        <option value="other">Other</option>
      </select>
    </label>
    <label>
      <span>Difficulty</span>
      <select bind:value={difficulty}>
        <option value="easy">Easy</option>
        <option value="medium">Medium</option>
        <option value="hard">Hard</option>
        <option value="insane">Insane</option>
        <option value="unknown">Unknown</option>
      </select>
    </label>
    <label>
      <span>Attack profile</span>
      <select bind:value={profile}>
        <option value="parrot">Parrot OS</option>
        <option value="kali">Kali</option>
      </select>
    </label>
    {#if mode === 'edit'}
      <label class="check">
        <input type="checkbox" bind:checked={retired} />
        <span>Retired box <small>(writeups may be published)</small></span>
      </label>
    {/if}
  </div>

  <fieldset>
    <legend>Variables <small>used in commands as <code>{'{{NAME}}'}</code></small></legend>
    {#each vars as row, i (i)}
      <div class="var">
        <input bind:value={row.k} placeholder="LPORT" spellcheck="false" maxlength="32" class="mono" />
        <input bind:value={row.v} placeholder="4444" spellcheck="false" maxlength="512" class="mono" />
        <button type="button" class="ghost" aria-label="Remove variable" onclick={() => vars.splice(i, 1)}>✕</button>
      </div>
    {/each}
    <button type="button" class="ghost add" onclick={() => vars.push({ k: '', v: '' })}>+ Add variable</button>
  </fieldset>

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <footer>
    <button type="button" class="ghost" onclick={oncancel}>Cancel</button>
    <button type="submit" class="primary" disabled={busy}>{mode === 'new' ? 'Create box' : 'Save'}</button>
  </footer>
</form>

<style>
  form {
    padding: 8px 20px 18px;
  }
  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px 14px;
  }
  .wide {
    grid-column: 1 / -1;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 12.5px;
    color: var(--muted);
  }
  label.check {
    flex-direction: row;
    align-items: center;
    grid-column: 1 / -1;
  }
  small {
    color: var(--muted);
    font-size: 11.5px;
  }
  input,
  select {
    padding: 7px 9px;
    border: 1px solid var(--border);
    border-radius: 5px;
    outline: none;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 13.5px;
  }
  input:focus,
  select:focus {
    border-color: var(--accent-dim);
  }
  .mono {
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  fieldset {
    margin: 16px 0 0;
    padding: 10px 0 0;
    border: 0;
    border-top: 1px solid var(--border);
  }
  legend {
    padding: 0 6px 0 0;
    color: var(--fg);
    font-size: 13px;
  }
  code {
    font-family: var(--font-mono);
    color: var(--code);
  }
  .var {
    display: grid;
    grid-template-columns: 140px 1fr 30px;
    gap: 6px;
    margin-top: 6px;
  }
  .ghost {
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--muted);
    font: inherit;
    cursor: pointer;
  }
  .ghost:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .add {
    margin-top: 8px;
    padding: 5px 8px;
    font-size: 12.5px;
  }
  .error {
    margin: 12px 0 0;
    color: var(--danger);
    font-size: 13px;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 18px;
  }
  footer .ghost {
    padding: 7px 14px;
  }
  .primary {
    padding: 7px 16px;
    border: 1px solid var(--accent);
    border-radius: 5px;
    background: var(--accent);
    color: var(--bg);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .primary:disabled {
    opacity: 0.6;
  }
</style>
