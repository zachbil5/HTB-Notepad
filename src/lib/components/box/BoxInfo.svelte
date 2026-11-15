<script lang="ts">
  // A box at a glance (the tree's info icon): techniques it linked, playbooks
  // it worked through, services, loot counts and timeline counts. It only
  // shows box_usage; clicking a technique, playbook or service opens its note.
  import { onMount } from 'svelte';
  import { api, errorMessage, type BoxUsage } from '$lib/api';
  import { elapsed } from '$lib/core/duration';
  import { noun } from '$lib/core/plural';

  interface Props {
    name: string;
    onopen: (path: string) => void;
  }
  let { name, onopen }: Props = $props();

  let u = $state<BoxUsage | null>(null);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      u = await api.boxUsage(name);
    } catch (e) {
      error = errorMessage(e);
    }
  });

  const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
  const pct = (n: number, of: number) => `${Math.min(100, (n / Math.max(1, of)) * 100)}%`;
</script>

<div class="info">
  {#if error}
    <p class="error">{error}</p>
  {:else if !u}
    <p class="muted">Loading…</p>
  {:else}
    {@const m = u.meta}
    <div class="facts">
      <span>{cap(m.os)}</span>
      <span class="diff {m.difficulty}">{cap(m.difficulty)}</span>
      <span>Phase: {cap(m.phase)}</span>
      <span>Profile: {cap(m.profile)}</span>
      {#if m.retired}<span>Retired</span>{/if}
    </div>
    <div class="tiles">
      <div class:on={!!m.userOwned}>
        <b>{m.userOwned ? elapsed(m.created, m.userOwned) || '◆' : '—'}</b><span>to user</span>
      </div>
      <div class:on={!!m.rootOwned}>
        <b>{m.rootOwned ? elapsed(m.created, m.rootOwned) || '◆' : '—'}</b><span>to root</span>
      </div>
      <div><b>{u.timeline.entries}</b><span>{noun(u.timeline.entries, 'timeline entry', 'timeline entries')}</span></div>
      <div><b>{u.timeline.findings}</b><span>{noun(u.timeline.findings, 'finding')}</span></div>
      <div><b>{u.timeline.deadEnds}</b><span>{noun(u.timeline.deadEnds, 'dead end')}</span></div>
    </div>

    <section>
      <h3>Techniques <small>{u.techniques.length}</small></h3>
      {#if u.techniques.length}
        <div class="pills">
          {#each u.techniques as t (t.path)}
            <button onclick={() => onopen(t.path)}>{t.title}</button>
          {/each}
        </div>
      {:else}
        <p class="muted">None linked yet. Link one from a note with [[Technique name]].</p>
      {/if}
    </section>

    <section>
      <h3>Playbooks <small>{u.playbooks.length}</small></h3>
      {#if u.playbooks.length}
        <ul class="pbs">
          {#each u.playbooks as p (p.id)}
            <li>
              <button class="link" onclick={() => onopen(p.path)}>{p.title}</button>
              <span class="bar" title="{p.done} done, {p.found} found, {p.skipped} skipped of {p.steps} steps">
                <i class="done" style:width={pct(p.done, p.steps)}></i><i class="found" style:width={pct(p.found, p.steps)}></i><i
                  class="skipped"
                  style:width={pct(p.skipped, p.steps)}
                ></i>
              </span>
              <span class="nums">{p.done} done · {p.found} found{p.skipped ? ` · ${p.skipped} skipped` : ''}</span>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="muted">No playbook steps marked yet.</p>
      {/if}
    </section>

    <section>
      <h3>Services <small>{u.services.length}</small></h3>
      {#if u.services.length}
        <div class="pills">
          {#each u.services as s (s.path)}
            <button onclick={() => onopen(s.path)}>{s.port}/{s.proto} {s.service}</button>
          {/each}
        </div>
      {:else}
        <p class="muted">No scan imported yet.</p>
      {/if}
    </section>

    <section>
      <h3>Loot</h3>
      <div class="loot">
        <span><b>{u.loot.credentials}</b> {noun(u.loot.credentials, 'credential')}</span>
        <span><b>{u.loot.users}</b> {noun(u.loot.users, 'user')}</span>
        <span><b>{u.loot.hashes}</b> {noun(u.loot.hashes, 'hash', 'hashes')} ({u.loot.cracked} cracked)</span>
        <span class:on={u.loot.userFlag}>{u.loot.userFlag ? '◆' : '◇'} user flag</span>
        <span class:on={u.loot.rootFlag}>{u.loot.rootFlag ? '◆' : '◇'} root flag</span>
      </div>
    </section>
  {/if}
</div>

<style>
  .info {
    padding: 2px 20px 18px;
    font-size: 13px;
  }
  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 12px;
  }
  .facts span {
    padding: 2px 8px;
    border: 1px solid var(--border);
    border-radius: 10px;
    color: var(--muted);
    font-size: 12px;
  }
  .diff.easy {
    color: var(--diff-easy);
  }
  .diff.medium {
    color: var(--diff-medium);
  }
  .diff.hard {
    color: var(--diff-hard);
  }
  .diff.insane {
    color: var(--diff-insane);
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 6px;
    margin-bottom: 6px;
  }
  .tiles div {
    display: flex;
    flex-direction: column;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
  }
  .tiles b {
    color: var(--fg-strong);
    font-size: 16px;
  }
  .tiles .on b {
    color: var(--accent);
  }
  .tiles span {
    color: var(--muted);
    font-size: 11.5px;
  }
  section {
    margin-top: 14px;
  }
  h3 {
    margin: 0 0 6px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
  }
  h3 small {
    margin-left: 4px;
    color: var(--accent);
    font-size: 11px;
  }
  .pills {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .pills button {
    padding: 3px 9px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  .pills button:hover {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .pbs {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .pbs li {
    display: grid;
    grid-template-columns: 1fr 120px auto;
    gap: 10px;
    align-items: center;
    padding: 3px 0;
  }
  .link {
    overflow: hidden;
    padding: 0;
    border: 0;
    background: none;
    color: var(--fg);
    font: inherit;
    text-align: left;
    white-space: nowrap;
    text-overflow: ellipsis;
    cursor: pointer;
  }
  .link:hover {
    color: var(--accent);
  }
  .bar {
    display: flex;
    height: 6px;
    overflow: hidden;
    border-radius: 3px;
    background: var(--hover);
  }
  .bar .done {
    background: var(--accent);
  }
  .bar .found {
    background: var(--code);
  }
  .bar .skipped {
    background: var(--muted);
  }
  .nums {
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
  }
  .loot {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    color: var(--muted);
  }
  .loot b {
    color: var(--fg-strong);
  }
  .loot .on {
    color: var(--accent);
  }
  .muted {
    margin: 0;
    color: var(--muted);
  }
</style>
