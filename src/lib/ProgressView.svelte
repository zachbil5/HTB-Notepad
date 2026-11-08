<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorMessage, type Progress } from './api';

  interface Props {
    onopen: (path: string) => void;
  }

  let { onopen }: Props = $props();

  let data = $state<Progress | null>(null);
  let error = $state<string | null>(null);
  let tab = $state<'boxes' | 'techniques'>('boxes');

  onMount(async () => {
    try {
      data = await api.getProgress();
    } catch (e) {
      error = errorMessage(e);
    }
  });

  function since(from: string | null, to: string | null): string {
    if (!from || !to) return '';
    const mins = Math.round((Date.parse(to) - Date.parse(from)) / 60000);
    if (!Number.isFinite(mins) || mins < 0) return '';
    return mins >= 1440 ? `${Math.floor(mins / 1440)}d ${Math.floor((mins % 1440) / 60)}h` : `${Math.floor(mins / 60)}h ${mins % 60}m`;
  }

  const stats = $derived.by(() => {
    const b = data?.boxes ?? [];
    return {
      total: b.length,
      user: b.filter((x) => x.userOwned).length,
      root: b.filter((x) => x.rootOwned).length,
      retired: b.filter((x) => x.retired).length,
    };
  });

  const used = $derived(data?.techniques.filter((t) => t.boxes.length > 0) ?? []);
  const unused = $derived(data?.techniques.filter((t) => t.boxes.length === 0) ?? []);
  const maxUse = $derived(Math.max(1, ...used.map((t) => t.boxes.length)));
</script>

<div class="progress">
  {#if error}
    <p class="error">{error}</p>
  {:else if !data}
    <p class="muted">Loading…</p>
  {:else}
    <div class="tiles">
      <div><b>{stats.total}</b><span>boxes</span></div>
      <div><b>{stats.user}</b><span>user owned</span></div>
      <div><b>{stats.root}</b><span>root owned</span></div>
      <div><b>{used.length}</b><span>techniques used</span></div>
    </div>

    <nav class="tabs">
      <button class:active={tab === 'boxes'} onclick={() => (tab = 'boxes')}>Boxes</button>
      <button class:active={tab === 'techniques'} onclick={() => (tab = 'techniques')}>Techniques</button>
    </nav>

    {#if tab === 'boxes'}
      {#if data.boxes.length === 0}
        <p class="muted">No boxes yet. Press Ctrl+Shift+B to start one.</p>
      {:else}
        <table>
          <thead>
            <tr><th>Box</th><th>Difficulty</th><th>Phase</th><th>User</th><th>Root</th><th></th></tr>
          </thead>
          <tbody>
            {#each data.boxes as b (b.name)}
              <tr>
                <td><button class="link" onclick={() => onopen(`boxes/${b.name}/box.md`)}>{b.name}</button> <span class="muted">{b.os}</span></td>
                <td class="diff {b.difficulty}">{b.difficulty}</td>
                <td>{b.phase}</td>
                <td>{#if b.userOwned}<span class="ok">◆</span> {since(b.created, b.userOwned)}{:else}<span class="muted">—</span>{/if}</td>
                <td>{#if b.rootOwned}<span class="ok">◆</span> {since(b.created, b.rootOwned)}{:else}<span class="muted">—</span>{/if}</td>
                <td class="muted">{b.retired ? 'retired' : ''}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="muted small">Times are from box creation to the owned milestone.</p>
      {/if}
      {#each data.broken as [name, err] (name)}
        <p class="error small">{name}: {err}</p>
      {/each}
    {:else}
      {#if data.techniques.length === 0}
        <p class="muted">
          No technique notes yet. Write <code>[[Technique name]]</code> in a box note and Ctrl+click it to create one.
        </p>
      {/if}
      <ul class="techs">
        {#each used as t (t.path)}
          <li>
            <button class="link" onclick={() => onopen(t.path)}>{t.title}</button>
            <span class="bar"><span style:width="{(t.boxes.length / maxUse) * 100}%"></span></span>
            <span class="count">{t.boxes.length} box{t.boxes.length === 1 ? '' : 'es'}</span>
            <span class="boxes muted">{t.boxes.join(', ')}</span>
          </li>
        {/each}
      </ul>
      {#if unused.length}
        <p class="muted small">Not linked from any box yet: {#each unused as t, i (t.path)}{i ? ', ' : ''}<button class="link small" onclick={() => onopen(t.path)}>{t.title}</button>{/each}</p>
      {/if}
    {/if}
  {/if}
</div>

<style>
  .progress {
    padding: 4px 20px 16px;
    font-size: 13px;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }
  .tiles div {
    display: flex;
    flex-direction: column;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
  }
  .tiles b {
    color: var(--accent);
    font-size: 22px;
    font-variant-numeric: tabular-nums;
  }
  .tiles span {
    color: var(--muted);
    font-size: 11.5px;
  }
  .tabs {
    display: flex;
    gap: 2px;
    margin: 14px 0 8px;
    border-bottom: 1px solid var(--border);
  }
  .tabs button {
    padding: 6px 12px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--muted);
    font: inherit;
    cursor: pointer;
  }
  .tabs button.active {
    border-bottom-color: var(--accent);
    color: var(--fg-strong);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }
  th {
    padding: 4px 8px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 500;
    text-align: left;
  }
  td {
    padding: 5px 8px;
    border-top: 1px solid var(--border);
    text-transform: none;
  }
  .diff {
    text-transform: capitalize;
  }
  .diff.easy {
    color: #9fef00;
  }
  .diff.medium {
    color: #ffb84d;
  }
  .diff.hard {
    color: #ff6b6b;
  }
  .diff.insane {
    color: #c084fc;
  }
  .ok {
    color: var(--accent);
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--fg-strong);
    font: inherit;
    cursor: pointer;
  }
  .link:hover {
    color: var(--accent);
    text-decoration: underline;
  }
  .techs {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .techs li {
    display: grid;
    grid-template-columns: minmax(120px, 1.2fr) 1fr 70px;
    gap: 4px 10px;
    align-items: center;
    padding: 6px 0;
    border-top: 1px solid var(--border);
  }
  .techs .link {
    text-align: left;
  }
  .bar {
    height: 6px;
    border-radius: 3px;
    background: var(--hover);
  }
  .bar span {
    display: block;
    height: 100%;
    border-radius: 3px;
    background: var(--accent);
  }
  .count {
    color: var(--fg);
    font-size: 12px;
    text-align: right;
  }
  .boxes {
    grid-column: 1 / -1;
    font-size: 11.5px;
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: 12px;
  }
  .error {
    color: var(--danger);
  }
  code {
    font-family: var(--font-mono);
    color: var(--code);
  }
</style>
