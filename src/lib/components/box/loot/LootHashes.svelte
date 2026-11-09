<script lang="ts">
  // Hashes: user, type, the hash itself and the (masked) cracked value.
  import type { HashEntry, Loot } from '$lib/api';
  import { createCopier } from '$lib/util/copier.svelte';
  import { createReveal, mask } from './reveal.svelte';

  interface Props {
    loot: Loot;
    onsave: (next: Partial<Loot>) => Promise<boolean>;
  }

  let { loot, onsave }: Props = $props();

  const reveal = createReveal();
  const copier = createCopier();
  const empty = (): HashEntry => ({ user: '', hash: '', kind: '', cracked: '' });
  let hash = $state<HashEntry>(empty());

  async function add(e: SubmitEvent) {
    e.preventDefault();
    if (!hash.hash.trim()) return;
    if (await onsave({ hashes: [...loot.hashes, { ...hash }] })) hash = empty();
  }
</script>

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
          <button class="secret" title="Cracked value: click to show / hide" onclick={() => reveal.toggle(id)}
            >cracked: {reveal.has(id) ? h.cracked : mask(h.cracked)}</button
          >
        {/if}
      </div>
      <button class="icon" title="Copy hash" onclick={() => copier.copy(id, h.hash)}>{copier.is(id) ? '✓' : '⧉'}</button>
      <button class="icon del" title="Remove" onclick={() => onsave({ hashes: loot.hashes.filter((_, j) => j !== i) })}>✕</button>
    </div>
  {/each}
  <form class="add grid4" onsubmit={add}>
    <input bind:value={hash.user} placeholder="user" spellcheck="false" />
    <input bind:value={hash.kind} placeholder="type (e.g. bcrypt)" spellcheck="false" />
    <input class="wide" bind:value={hash.hash} placeholder="hash" spellcheck="false" />
    <input class="wide" bind:value={hash.cracked} type="password" placeholder="cracked value (optional)" autocomplete="off" />
    <button class="secondary">Add hash</button>
  </form>
</section>

<style>
  .hash {
    overflow: hidden;
    max-width: 100%;
    color: var(--muted);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
