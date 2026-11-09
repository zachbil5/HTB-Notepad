<script lang="ts">
  // Credentials: service, username, masked secret and where it was found.
  import type { Credential, Loot } from '$lib/api';
  import { createCopier } from '$lib/util/copier.svelte';
  import { createReveal, mask } from './reveal.svelte';

  interface Props {
    loot: Loot;
    onsave: (next: Partial<Loot>) => Promise<boolean>;
  }

  let { loot, onsave }: Props = $props();

  const reveal = createReveal();
  const copier = createCopier();
  const empty = (): Credential => ({ service: '', username: '', secret: '', source: '' });
  let cred = $state<Credential>(empty());

  async function add(e: SubmitEvent) {
    e.preventDefault();
    if (!cred.username.trim() && !cred.secret.trim()) return;
    if (await onsave({ credentials: [...loot.credentials, { ...cred }] })) cred = empty();
  }
</script>

<section>
  <h3>Credentials <span class="muted">{loot.credentials.length}</span></h3>
  {#each loot.credentials as c, i (i)}
    {@const id = `cred:${i}`}
    <div class="row">
      <div class="cells">
        <span class="svc">{c.service || '—'}</span>
        <span class="user">{c.username}</span>
        <button class="secret" title="Click to show / hide" onclick={() => reveal.toggle(id)}>{reveal.has(id) ? c.secret : mask(c.secret)}</button>
        {#if c.source}<span class="src">from {c.source}</span>{/if}
      </div>
      <button class="icon" title="Copy password" disabled={!c.secret} onclick={() => copier.copy(id, c.secret)}>{copier.is(id) ? '✓' : '⧉'}</button>
      <button class="icon del" title="Remove" onclick={() => onsave({ credentials: loot.credentials.filter((_, j) => j !== i) })}>✕</button>
    </div>
  {/each}
  <form class="add grid4" onsubmit={add}>
    <input bind:value={cred.service} placeholder="service" spellcheck="false" />
    <input bind:value={cred.username} placeholder="username" spellcheck="false" />
    <input bind:value={cred.secret} type="password" placeholder="password / key" autocomplete="off" />
    <input bind:value={cred.source} placeholder="found in" spellcheck="false" />
    <button class="secondary">Add credential</button>
  </form>
</section>

<style>
  .src {
    color: var(--muted);
    font-family: var(--font-ui);
  }
</style>
