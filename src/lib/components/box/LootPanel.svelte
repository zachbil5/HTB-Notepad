<script lang="ts">
  // The masked loot view (docs/features.md#loot): flags, credentials, users and hashes.
  // Each section is its own component; the styles they share are here.
  import type { Loot } from '$lib/api';
  import LootCredentials from '$lib/components/box/loot/LootCredentials.svelte';
  import LootFlags from '$lib/components/box/loot/LootFlags.svelte';
  import LootHashes from '$lib/components/box/loot/LootHashes.svelte';
  import LootUsers from '$lib/components/box/loot/LootUsers.svelte';

  interface Props {
    loot: Loot;
    /** Save the whole loot; resolves true on success. */
    onsave: (loot: Loot) => Promise<boolean>;
  }

  let { loot, onsave }: Props = $props();

  /** Sections change one part; the rest of the loot is saved as it is. */
  const save = (next: Partial<Loot>) => onsave({ ...loot, ...next });
</script>

<div class="loot">
  <header><h2>Loot</h2><span class="muted">kept out of git · masked on screen</span></header>
  <LootFlags {loot} onsave={save} />
  <LootCredentials {loot} onsave={save} />
  <LootUsers {loot} onsave={save} />
  <LootHashes {loot} onsave={save} />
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
  header .muted {
    font-size: 11.5px;
  }

  /* Shared by the section components inside the loot view. */
  .loot :global(section) {
    padding: 10px 14px 12px;
    border-bottom: 1px solid var(--border);
  }
  .loot :global(h3) {
    margin: 0 0 8px;
    color: var(--accent);
    font-size: 12.5px;
  }
  .loot :global(h3 .muted) {
    font-size: 11.5px;
    font-weight: 400;
  }
  .loot :global(input) {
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
  .loot :global(input:focus) {
    border-color: var(--accent-dim);
  }
  .loot :global(.secondary) {
    font-size: 12px;
  }
  .loot :global(.row) {
    display: flex;
    align-items: flex-start;
    gap: 4px;
    padding: 5px 0;
    border-bottom: 1px dashed var(--border);
  }
  .loot :global(.cells) {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 4px 8px;
    min-width: 0;
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .loot :global(.svc) {
    color: var(--link);
  }
  .loot :global(.user) {
    color: var(--fg-strong);
  }
  .loot :global(.secret) {
    padding: 0;
    border: 0;
    background: none;
    color: var(--code);
    font: inherit;
    cursor: pointer;
  }
  .loot :global(.icon) {
    width: 26px;
    height: 24px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .loot :global(.icon:hover:not(:disabled)) {
    background: var(--hover);
    color: var(--fg);
  }
  .loot :global(.icon:disabled) {
    opacity: 0.4;
  }
  .loot :global(.del:hover) {
    color: var(--danger) !important;
  }
  .loot :global(.add) {
    margin-top: 8px;
  }
  .loot :global(.grid4) {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px;
  }
  .loot :global(.grid4 .wide),
  .loot :global(.grid4 .secondary) {
    grid-column: 1 / -1;
  }
</style>
