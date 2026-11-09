<script lang="ts">
  // Usernames found on the box, as copyable chips.
  import type { Loot } from '$lib/api';
  import { createCopier } from '$lib/util/copier.svelte';

  interface Props {
    loot: Loot;
    onsave: (next: Partial<Loot>) => Promise<boolean>;
  }

  let { loot, onsave }: Props = $props();

  const copier = createCopier();
  let newUser = $state('');

  async function add(e: SubmitEvent) {
    e.preventDefault();
    const names = newUser.split(/[\s,]+/).filter(Boolean);
    if (!names.length) return;
    if (await onsave({ users: [...loot.users, ...names] })) newUser = '';
  }
</script>

<section>
  <h3>Users <span class="muted">{loot.users.length}</span></h3>
  <div class="chips">
    {#each loot.users as u, i (u)}
      <span class="chip">
        <button class="name" title="Copy" onclick={() => copier.copy(`user:${i}`, u)}>{copier.is(`user:${i}`) ? 'copied' : u}</button>
        <button class="x" title="Remove" onclick={() => onsave({ users: loot.users.filter((_, j) => j !== i) })}>✕</button>
      </span>
    {/each}
  </div>
  <form class="add inline" onsubmit={add}>
    <input bind:value={newUser} placeholder="add usernames (space separated)" spellcheck="false" />
    <button class="secondary">Add</button>
  </form>
</section>

<style>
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
  .inline {
    display: flex;
    gap: 4px;
  }
  .inline input {
    flex: 1;
  }
</style>
