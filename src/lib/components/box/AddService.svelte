<script lang="ts">
  // Add a service without a scan (docs/features.md#adding-a-service-by-hand): search the common services,
  // pick one (or type a port and name of your own), adjust the port if it
  // runs somewhere unusual, and add it. The form below the list is exactly
  // what gets added; Rust cleans and checks it (services::add).
  import { onMount } from 'svelte';
  import type { ServiceSummary } from '$lib/api';
  import { parseCustom, searchServices, type KnownService } from '$lib/core/services';

  interface Props {
    /** The box's services, so ones already added are marked. */
    existing: ServiceSummary[];
    /** Resolves to an error message, or null once added. */
    onadd: (port: number, proto: string, service: string) => Promise<string | null>;
    oncancel: () => void;
  }
  let { existing, onadd, oncancel }: Props = $props();

  let query = $state('');
  let active = $state(0);
  let name = $state('');
  let port = $state<number | null>(null);
  let proto = $state<'tcp' | 'udp'>('tcp');
  let error = $state<string | null>(null);
  let busy = $state(false);
  let search: HTMLInputElement;
  let list = $state<HTMLUListElement>();

  const results = $derived(searchServices(query));
  const taken = (p: number | null, pr: string) => existing.some((e) => e.port === p && e.proto === pr);
  const valid = $derived(!!name.trim() && port !== null && port >= 1 && port <= 65535 && !taken(port, proto));

  onMount(() => search.focus());

  function pick(k: KnownService) {
    [name, port, proto] = [k.name, k.port, k.proto];
    error = null;
  }

  // The form follows the search: the top match, or what was typed.
  $effect(() => {
    void query;
    active = 0;
    const top = results[0];
    if (top) pick(top);
    else if (query.trim()) {
      const c = parseCustom(query);
      [name, port] = [c.name, c.port];
    }
  });

  function move(by: number) {
    if (!results.length) return;
    active = (active + by + results.length) % results.length;
    pick(results[active]);
    list?.children[active]?.scrollIntoView({ block: 'nearest' });
  }

  async function add() {
    if (busy || !valid || port === null) return;
    busy = true;
    error = await onadd(port, proto, name.trim());
    busy = false;
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      move(e.key === 'ArrowDown' ? 1 : -1);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      void add();
    }
  }
</script>

<div class="add">
  <input
    bind:this={search}
    bind:value={query}
    {onkeydown}
    placeholder="Search by name, port or description: smb, 445, database…"
    aria-label="Search services"
    aria-controls="service-list"
    spellcheck="false"
  />

  {#if results.length}
    <ul id="service-list" bind:this={list} role="listbox" aria-label="Common services">
      {#each results as k, i (`${k.name}/${k.port}/${k.proto}`)}
        {@const on = existing.find((e) => e.port === k.port && e.proto === k.proto)}
        <li role="option" aria-selected={i === active}>
          <button
            type="button"
            class:active={i === active}
            onclick={() => {
              active = i;
              pick(k);
            }}
            ondblclick={() => void add()}
          >
            <span class="port">{k.port}/{k.proto}</span>
            <span class="name">{k.name}</span>
            <span class="label">{k.label}</span>
            {#if on}<span class="has" title="This box has a note for {k.port}/{k.proto}: {on.service}">{on.service === k.name ? 'added' : 'port in use'}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="none">No common service matches. Fill in the port and name below to add it anyway.</p>
  {/if}

  <div class="form">
    <label>Service <input bind:value={name} placeholder="e.g. webmin" spellcheck="false" /></label>
    <label class="num">Port <input type="number" min="1" max="65535" bind:value={port} /></label>
    <label class="num"
      >Protocol
      <select bind:value={proto}>
        <option value="tcp">tcp</option>
        <option value="udp">udp</option>
      </select>
    </label>
  </div>
  {#if error}
    <p class="error">{error}</p>
  {:else if port !== null && taken(port, proto)}
    <p class="error">This box already has a note for {port}/{proto}.</p>
  {/if}

  <footer>
    <span class="meta"><kbd>↑</kbd><kbd>↓</kbd> pick · <kbd>Enter</kbd> add · <kbd>Esc</kbd> cancel</span>
    <button type="button" class="ghost" onclick={oncancel}>Cancel</button>
    <button type="button" class="primary" disabled={busy || !valid} onclick={add}>
      Add {port ?? ''}{port ? `/${proto}` : ''} {name.trim()}
    </button>
  </footer>
</div>

<style>
  .add {
    padding: 6px 20px 16px;
  }
  input,
  select {
    width: 100%;
    padding: 7px 10px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
  }
  ul {
    max-height: 260px;
    margin: 8px 0 0;
    padding: 0;
    overflow: auto;
    border: 1px solid var(--border);
    border-radius: 5px;
    list-style: none;
  }
  li button {
    display: grid;
    grid-template-columns: 80px 120px minmax(0, 1fr) auto;
    gap: 8px;
    align-items: baseline;
    width: 100%;
    padding: 5px 10px;
    border: 0;
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  li button:hover {
    background: var(--hover);
  }
  li button.active {
    background: var(--hover);
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .port {
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .name {
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  .label {
    overflow: hidden;
    color: var(--muted);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .has {
    color: var(--accent);
    font-size: 11.5px;
  }
  .none {
    margin: 10px 0 0;
    color: var(--muted);
    font-size: 13px;
  }
  .form {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 110px 100px;
    gap: 10px;
    margin-top: 12px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: var(--muted);
    font-size: 12px;
  }
  .error {
    margin: 8px 0 0;
    color: var(--danger);
    font-size: 12.5px;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 14px;
  }
  .meta {
    flex: 1;
    color: var(--muted);
    font-size: 12px;
  }
  kbd {
    padding: 0 4px;
    border: 1px solid var(--border);
    border-radius: 3px;
    font-family: var(--font-mono);
    font-size: 11px;
  }
</style>
