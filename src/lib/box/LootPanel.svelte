<script lang="ts">
  import type { Credential, HashEntry, Loot } from '../api';
  import { copyText } from '../clipboard';
  import { COPIED_MS } from '../timings';

  interface Props {
    loot: Loot;
    /** Save the whole loot; resolves true on success. */
    onsave: (loot: Loot) => Promise<boolean>;
  }

  let { loot, onsave }: Props = $props();

  // Secrets stay masked unless revealed one at a time.
  let revealed = $state<Set<string>>(new Set());
  let copied = $state<string | null>(null);

  let cred = $state<Credential>({ service: '', username: '', secret: '', source: '' });
  let hash = $state<HashEntry>({ user: '', hash: '', kind: '', cracked: '' });
  let newUser = $state('');
  let userFlag = $state('');
  let rootFlag = $state('');
  let flagsLoadedFrom: Loot | undefined;

  // Refresh the flag inputs whenever saved loot changes (not while typing).
  $effect(() => {
    if (loot !== flagsLoadedFrom) {
      flagsLoadedFrom = loot;
      userFlag = loot.userFlag;
      rootFlag = loot.rootFlag;
    }
  });

  const HEX32 = /^[0-9a-f]{32}$/i;
  const flagHint = (f: string) => (f && !HEX32.test(f) ? 'HTB flags are usually 32 hex characters' : '');

  function toggle(id: string) {
    const next = new Set(revealed);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    revealed = next;
  }

  async function copy(id: string, text: string) {
    if (await copyText(text)) {
      copied = id;
      setTimeout(() => copied === id && (copied = null), COPIED_MS);
    }
  }

  const mask = (s: string) => (s ? '•'.repeat(Math.min(Math.max(s.length, 6), 12)) : '');

  async function save(next: Partial<Loot>) {
    return onsave({ ...loot, ...next });
  }

  async function addCred(e: SubmitEvent) {
    e.preventDefault();
    if (!cred.username.trim() && !cred.secret.trim()) return;
    if (await save({ credentials: [...loot.credentials, { ...cred }] })) {
      cred = { service: '', username: '', secret: '', source: '' };
    }
  }

  async function addHash(e: SubmitEvent) {
    e.preventDefault();
    if (!hash.hash.trim()) return;
    if (await save({ hashes: [...loot.hashes, { ...hash }] })) hash = { user: '', hash: '', kind: '', cracked: '' };
  }

  async function addUser(e: SubmitEvent) {
    e.preventDefault();
    const names = newUser.split(/[\s,]+/).filter(Boolean);
    if (!names.length) return;
    if (await save({ users: [...loot.users, ...names] })) newUser = '';
  }
</script>

<div class="loot">
  <header><h2>Loot</h2><span class="muted">kept out of git · masked on screen</span></header>

  <section>
    <h3>Flags</h3>
    <form
      class="flags"
      onsubmit={(e) => {
        e.preventDefault();
        void save({ userFlag: userFlag.trim(), rootFlag: rootFlag.trim() });
      }}
    >
      {#each [{ id: 'user', label: 'User' }, { id: 'root', label: 'Root' }] as f (f.id)}
        {@const value = f.id === 'user' ? userFlag : rootFlag}
        <label>
          <span>{f.label}</span>
          {#if f.id === 'user'}
            <input type={revealed.has('flag:user') ? 'text' : 'password'} bind:value={userFlag} spellcheck="false" autocomplete="off" maxlength="128" />
          {:else}
            <input type={revealed.has('flag:root') ? 'text' : 'password'} bind:value={rootFlag} spellcheck="false" autocomplete="off" maxlength="128" />
          {/if}
          <button type="button" class="icon" title="Show / hide" onclick={() => toggle(`flag:${f.id}`)}>👁</button>
          <button type="button" class="icon" title="Copy" disabled={!value} onclick={() => copy(`flag:${f.id}`, value)}
            >{copied === `flag:${f.id}` ? '✓' : '⧉'}</button
          >
        </label>
        {#if flagHint(value)}<p class="hint">{flagHint(value)}</p>{/if}
      {/each}
      <button class="secondary" disabled={userFlag.trim() === loot.userFlag && rootFlag.trim() === loot.rootFlag}>Save flags</button>
      <p class="hint muted">Saving a flag also ticks User / Root owned. Flag values never go into the timeline.</p>
    </form>
  </section>

  <section>
    <h3>Credentials <span class="muted">{loot.credentials.length}</span></h3>
    {#each loot.credentials as c, i (i)}
      {@const id = `cred:${i}`}
      <div class="row">
        <div class="cells">
          <span class="svc">{c.service || '—'}</span>
          <span class="user">{c.username}</span>
          <button class="secret" title="Click to show / hide" onclick={() => toggle(id)}>{revealed.has(id) ? c.secret : mask(c.secret)}</button>
          {#if c.source}<span class="src">from {c.source}</span>{/if}
        </div>
        <button class="icon" title="Copy password" disabled={!c.secret} onclick={() => copy(id, c.secret)}>{copied === id ? '✓' : '⧉'}</button>
        <button class="icon del" title="Remove" onclick={() => save({ credentials: loot.credentials.filter((_, j) => j !== i) })}>✕</button>
      </div>
    {/each}
    <form class="add grid4" onsubmit={addCred}>
      <input bind:value={cred.service} placeholder="service" spellcheck="false" />
      <input bind:value={cred.username} placeholder="username" spellcheck="false" />
      <input bind:value={cred.secret} type="password" placeholder="password / key" autocomplete="off" />
      <input bind:value={cred.source} placeholder="found in" spellcheck="false" />
      <button class="secondary">Add credential</button>
    </form>
  </section>

  <section>
    <h3>Users <span class="muted">{loot.users.length}</span></h3>
    <div class="chips">
      {#each loot.users as u, i (u)}
        <span class="chip">
          <button class="name" title="Copy" onclick={() => copy(`user:${i}`, u)}>{copied === `user:${i}` ? 'copied' : u}</button>
          <button class="x" title="Remove" onclick={() => save({ users: loot.users.filter((_, j) => j !== i) })}>✕</button>
        </span>
      {/each}
    </div>
    <form class="add inline" onsubmit={addUser}>
      <input bind:value={newUser} placeholder="add usernames (space separated)" spellcheck="false" />
      <button class="secondary">Add</button>
    </form>
  </section>

  <section>
    <h3>Hashes <span class="muted">{loot.hashes.length}</span></h3>
    {#each loot.hashes as h, i (i)}
      {@const id = `hash:${i}`}
      <div class="row">
        <div class="cells">
          <span class="user">{h.user || '—'}</span>
          {#if h.kind}<span class="svc">{h.kind}</span>{/if}
          <span class="hash" title={h.hash}>{h.hash}</span>
          {#if h.cracked}
            <button class="secret" title="Cracked value: click to show / hide" onclick={() => toggle(`${id}:c`)}
              >cracked: {revealed.has(`${id}:c`) ? h.cracked : mask(h.cracked)}</button
            >
          {/if}
        </div>
        <button class="icon" title="Copy hash" onclick={() => copy(id, h.hash)}>{copied === id ? '✓' : '⧉'}</button>
        <button class="icon del" title="Remove" onclick={() => save({ hashes: loot.hashes.filter((_, j) => j !== i) })}>✕</button>
      </div>
    {/each}
    <form class="add grid4" onsubmit={addHash}>
      <input bind:value={hash.user} placeholder="user" spellcheck="false" />
      <input bind:value={hash.kind} placeholder="type (e.g. bcrypt)" spellcheck="false" />
      <input class="wide" bind:value={hash.hash} placeholder="hash" spellcheck="false" />
      <input class="wide" bind:value={hash.cracked} type="password" placeholder="cracked value (optional)" autocomplete="off" />
      <button class="secondary">Add hash</button>
    </form>
  </section>
</div>

<style>
  .loot {
    font-size: 13px;
  }
  header {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: baseline;
    gap: 10px;
    padding: 10px 14px;
    border-bottom: 1px solid var(--border);
    background: var(--panel);
  }
  h2 {
    margin: 0;
    color: var(--fg-strong);
    font-size: 13px;
  }
  section {
    padding: 10px 14px 12px;
    border-bottom: 1px solid var(--border);
  }
  h3 {
    margin: 0 0 8px;
    color: var(--accent);
    font-size: 12.5px;
  }
  .muted {
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 400;
  }
  .flags label {
    display: grid;
    grid-template-columns: 40px 1fr 28px 28px;
    gap: 4px;
    align-items: center;
    margin-bottom: 6px;
    color: var(--muted);
  }
  .hint {
    margin: 0 0 6px 44px;
    color: var(--code);
    font-size: 11.5px;
  }
  .hint.muted {
    margin: 6px 0 0;
    color: var(--muted);
  }
  input {
    min-width: 0;
    padding: 5px 7px;
    border: 1px solid var(--border);
    border-radius: 4px;
    outline: none;
    background: var(--bg);
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: 12px;
  }
  input:focus {
    border-color: var(--accent-dim);
  }
  .row {
    display: flex;
    align-items: flex-start;
    gap: 4px;
    padding: 5px 0;
    border-bottom: 1px dashed var(--border);
  }
  .cells {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 4px 8px;
    min-width: 0;
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .svc {
    color: var(--link);
  }
  .user {
    color: var(--fg-strong);
  }
  .src {
    color: var(--muted);
    font-family: var(--font-ui);
  }
  .hash {
    overflow: hidden;
    max-width: 100%;
    color: var(--muted);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .secret {
    padding: 0;
    border: 0;
    background: none;
    color: var(--code);
    font: inherit;
    cursor: pointer;
  }
  .icon {
    width: 26px;
    height: 24px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .icon:hover:not(:disabled) {
    background: var(--hover);
    color: var(--fg);
  }
  .icon:disabled {
    opacity: 0.4;
  }
  .del:hover {
    color: var(--danger) !important;
  }
  .add {
    margin-top: 8px;
  }
  .grid4 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px;
  }
  .grid4 .wide {
    grid-column: 1 / -1;
  }
  .grid4 .secondary {
    grid-column: 1 / -1;
  }
  .inline {
    display: flex;
    gap: 4px;
  }
  .inline input {
    flex: 1;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .chip {
    display: inline-flex;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 4px;
  }
  .chip button {
    padding: 2px 6px;
    border: 0;
    background: var(--bg);
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: 12px;
    cursor: pointer;
  }
  .chip .x {
    color: var(--muted);
  }
  .chip .x:hover {
    color: var(--danger);
  }
  .secondary {
    padding: 5px 10px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .secondary:hover:not(:disabled) {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .secondary:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
