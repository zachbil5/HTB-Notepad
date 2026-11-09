<script lang="ts">
  // User and root flags, masked, with copy. Saving one ticks that milestone.
  import type { Loot } from '$lib/api';
  import { createCopier } from '$lib/util/copier.svelte';
  import { createReveal, flagHint } from './reveal.svelte';

  interface Props {
    loot: Loot;
    onsave: (next: Partial<Loot>) => Promise<boolean>;
  }

  let { loot, onsave }: Props = $props();

  const reveal = createReveal();
  const copier = createCopier();
  let userFlag = $state('');
  let rootFlag = $state('');
  let loadedFrom: Loot | undefined;

  // Refresh the inputs whenever saved loot changes (not while typing).
  $effect(() => {
    if (loot !== loadedFrom) {
      loadedFrom = loot;
      userFlag = loot.userFlag;
      rootFlag = loot.rootFlag;
    }
  });

  const unchanged = $derived(userFlag.trim() === loot.userFlag && rootFlag.trim() === loot.rootFlag);

  function submit(e: SubmitEvent) {
    e.preventDefault();
    void onsave({ userFlag: userFlag.trim(), rootFlag: rootFlag.trim() });
  }
</script>

<section>
  <h3>Flags</h3>
  <form onsubmit={submit}>
    {#each [{ id: 'user', label: 'User' }, { id: 'root', label: 'Root' }] as f (f.id)}
      {@const value = f.id === 'user' ? userFlag : rootFlag}
      <label>
        <span>{f.label}</span>
        {#if f.id === 'user'}
          <input type={reveal.has('user') ? 'text' : 'password'} bind:value={userFlag} spellcheck="false" autocomplete="off" maxlength="128" />
        {:else}
          <input type={reveal.has('root') ? 'text' : 'password'} bind:value={rootFlag} spellcheck="false" autocomplete="off" maxlength="128" />
        {/if}
        <button type="button" class="icon" title="Show / hide" onclick={() => reveal.toggle(f.id)}>👁</button>
        <button type="button" class="icon" title="Copy" disabled={!value} onclick={() => copier.copy(f.id, value)}
          >{copier.is(f.id) ? '✓' : '⧉'}</button
        >
      </label>
      {#if flagHint(value)}<p class="hint">{flagHint(value)}</p>{/if}
    {/each}
    <button class="secondary" disabled={unchanged}>Save flags</button>
    <p class="note">Saving a flag also ticks User / Root owned. Flag values never go into the timeline.</p>
  </form>
</section>

<style>
  label {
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
  .note {
    margin: 6px 0 0;
    color: var(--muted);
    font-size: 11.5px;
  }
</style>
