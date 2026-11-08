<script lang="ts">
  import type { BoxPatch, BoxView, Phase } from '../api';
  import { copyText } from '../clipboard';
  import { fx } from '../fx/prefs.svelte';

  interface Props {
    box: BoxView;
    activePath: string | null;
    onopen: (path: string) => void;
    onupdate: (patch: BoxPatch) => void;
    onedit: () => void;
    onlog: () => void;
    onimport: () => void;
    onexport: () => void;
    /** Importable files waiting in the shared-folder inbox. */
    inboxCount: number;
    guideOpen: boolean;
    ontoggleguide: () => void;
  }

  let { box, activePath, onopen, onupdate, onedit, onlog, onimport, onexport, inboxCount, guideOpen, ontoggleguide }: Props =
    $props();
  const m = $derived(box.meta);

  type Step =
    | { kind: 'phase'; id: Phase; label: string }
    | { kind: 'milestone'; id: 'user' | 'root'; label: string };

  // Phases are what you're working on; User/Root are milestones you tick.
  const steps: Step[] = [
    { kind: 'phase', id: 'recon', label: 'Recon' },
    { kind: 'phase', id: 'enum', label: 'Enum' },
    { kind: 'phase', id: 'foothold', label: 'Foothold' },
    { kind: 'milestone', id: 'user', label: 'User' },
    { kind: 'phase', id: 'privesc', label: 'PrivEsc' },
    { kind: 'milestone', id: 'root', label: 'Root' },
    { kind: 'phase', id: 'retro', label: 'Retro' },
  ];
  const order: Phase[] = ['recon', 'enum', 'foothold', 'privesc', 'retro'];
  const current = $derived(order.indexOf(m.phase));

  const owned = (id: 'user' | 'root') => (id === 'user' ? m.userOwned : m.rootOwned);
  const when = (iso: string | null) => (iso ? new Date(iso).toLocaleString() : '');

  let copied = $state<string | null>(null);
  async function copy(id: string, text: string) {
    if (!(await copyText(text))) return;
    copied = id;
    setTimeout(() => copied === id && (copied = null), 1200);
  }

  // Values are validated in Rust (IP / hostname rules), so this is safe to paste.
  const names = $derived([m.domain, ...m.hosts].filter((h): h is string => !!h));
  const hostsLine = $derived(
    m.ip && names.length ? `echo '${m.ip} ${names.join(' ')}' | sudo tee -a /etc/hosts` : null,
  );

  const tabs = $derived([
    { label: 'Notes', path: box.notes },
    { label: 'Timeline', path: box.timeline },
    { label: 'Loot', path: box.loot },
    ...(box.retro ? [{ label: 'Retro', path: box.retro }] : []),
  ]);
</script>

<section class="box">
  <div class="title-row">
    <h1>{m.name}</h1>
    <span class="badge">{m.os}</span>
    <span class="badge diff {m.difficulty}">{m.difficulty}</span>
    <span class="badge">{m.profile}</span>
    {#if m.retired}<span class="badge">retired</span>{/if}
    {#if fx.effects && m.rootOwned}<span class="pwned" title="Root owned {when(m.rootOwned)}">PWNED</span>{/if}
    <span class="spacer"></span>
    <button class="btn" title="Import nmap output (Ctrl+I)" onclick={onimport}>
      ⇩ Import scan{#if inboxCount}<span class="badge-count">{inboxCount}</span>{/if}
    </button>
    <button class="btn" title="Log to timeline (Ctrl+L)" onclick={onlog}>✎ Log</button>
    <button class="btn" class:on={guideOpen} title="Toggle playbook panel (Ctrl+G)" onclick={ontoggleguide}>☰ Guide</button>
    <button class="btn" title="Export a redacted writeup (retired boxes only)" onclick={onexport}>⇪ Export</button>
    <button class="btn" title="Edit box details" onclick={onedit}>Edit</button>
  </div>

  <div class="chips">
    {#if m.ip}
      <button class="chip" title="Copy IP" onclick={() => copy('ip', m.ip!)}>
        <span class="k">IP</span><span class="v">{copied === 'ip' ? 'copied' : m.ip}</span>
      </button>
    {:else}
      <button class="chip missing" onclick={onedit}><span class="k">IP</span><span class="v">set target IP</span></button>
    {/if}
    {#each names as h (h)}
      <button class="chip" title="Copy hostname" onclick={() => copy(`h:${h}`, h)}>
        <span class="v">{copied === `h:${h}` ? 'copied' : h}</span>
      </button>
    {/each}
    {#if hostsLine}
      <button class="chip" title={hostsLine} onclick={() => copy('hosts', hostsLine)}>
        <span class="k">/etc/hosts</span><span class="v">{copied === 'hosts' ? 'copied' : 'copy line'}</span>
      </button>
    {/if}
    {#each Object.entries(m.vars) as [k, v] (k)}
      <button class="chip" title="Copy value of {k}" onclick={() => copy(`v:${k}`, v)}>
        <span class="k">{k}</span><span class="v">{copied === `v:${k}` ? 'copied' : v}</span>
      </button>
    {/each}
  </div>

  <ol class="stepper" aria-label="Progress">
    {#each steps as s (s.id)}
      {#if s.kind === 'phase'}
        {@const idx = order.indexOf(s.id)}
        <li>
          <button
            class="step"
            class:done={idx < current}
            class:current={idx === current}
            aria-current={idx === current ? 'step' : undefined}
            onclick={() => onupdate({ phase: s.id })}
          >
            {s.label}
          </button>
        </li>
      {:else}
        {@const o = owned(s.id)}
        <li>
          <button
            class="milestone"
            class:owned={!!o}
            title={o ? `${s.label} owned ${when(o)} (click to unmark)` : `Mark ${s.label.toLowerCase()} as owned`}
            aria-pressed={!!o}
            onclick={() => onupdate(s.id === 'user' ? { userOwned: !o } : { rootOwned: !o })}
          >
            <span class="flag">{o ? '◆' : '◇'}</span>{s.label}
          </button>
        </li>
      {/if}
    {/each}
  </ol>

  <nav class="tabs">
    {#each tabs as t (t.path)}
      <button class="tab" class:active={activePath === t.path} onclick={() => onopen(t.path)}>{t.label}</button>
    {/each}
    {#if box.services.length}<span class="sep" aria-hidden="true"></span>{/if}
    {#each box.services as s (s.path)}
      <button class="tab svc" class:active={activePath === s.path} title={s.banner || s.service} onclick={() => onopen(s.path)}>
        <span class="port">{s.port}</span>{s.service}
      </button>
    {/each}
  </nav>
</section>

<style>
  .box {
    padding: 14px 20px 0;
    border-bottom: 1px solid var(--border);
    background: var(--panel);
  }
  .title-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  h1 {
    margin: 0 6px 0 0;
    font-size: 20px;
    color: var(--fg-strong);
  }
  .badge {
    padding: 1px 8px;
    border: 1px solid var(--border);
    border-radius: 999px;
    color: var(--muted);
    font-size: 11.5px;
    text-transform: capitalize;
  }
  .diff.easy {
    color: #9fef00;
    border-color: #3c5a00;
  }
  .diff.medium {
    color: #ffb84d;
    border-color: #5c4318;
  }
  .diff.hard {
    color: #ff6b6b;
    border-color: #5c2424;
  }
  .diff.insane {
    color: #c084fc;
    border-color: #48306a;
  }
  .spacer {
    flex: 1;
  }
  .pwned {
    margin-left: 6px;
    padding: 0 7px;
    border: 2px solid #ff4d4d;
    border-radius: 4px;
    color: #ff4d4d;
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-weight: 800;
    letter-spacing: 2px;
    transform: rotate(-6deg);
    opacity: 0.9;
  }
  .btn {
    padding: 4px 10px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  .btn:hover {
    border-color: var(--accent-dim);
    color: var(--accent);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
  .chip {
    display: inline-flex;
    overflow: hidden;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    font-family: var(--font-mono);
    font-size: 12px;
    cursor: pointer;
  }
  .chip span {
    padding: 3px 8px;
  }
  .chip .k {
    background: var(--hover);
    color: var(--muted);
  }
  .chip .v {
    color: var(--code);
  }
  .chip:hover {
    border-color: var(--accent-dim);
  }
  .chip.missing .v {
    color: var(--muted);
    font-style: italic;
  }

  .stepper {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin: 12px 0 0;
    padding: 0;
    list-style: none;
  }
  .stepper li {
    display: flex;
    align-items: center;
  }
  .stepper li + li::before {
    content: '';
    width: 12px;
    height: 1px;
    margin-right: 4px;
    background: var(--border);
  }
  .step,
  .milestone {
    padding: 3px 10px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .step:hover,
  .milestone:hover {
    color: var(--fg);
  }
  .step.done {
    color: var(--fg);
    border-color: var(--accent-dim);
  }
  .step.current {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }
  .milestone {
    border-style: dashed;
  }
  .milestone .flag {
    margin-right: 4px;
  }
  .milestone.owned {
    border-style: solid;
    border-color: var(--accent);
    color: var(--accent);
  }

  .btn.on {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .badge-count {
    margin-left: 6px;
    padding: 0 6px;
    border-radius: 999px;
    background: var(--accent);
    color: var(--bg);
    font-size: 11px;
    font-weight: 700;
  }
  .sep {
    width: 1px;
    margin: 6px 6px;
    background: var(--border);
  }
  .tab.svc {
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .tab .port {
    margin-right: 5px;
    color: var(--code);
  }
  .tabs {
    overflow-x: auto;
    display: flex;
    gap: 2px;
    margin-top: 10px;
  }
  .tab {
    padding: 6px 12px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .tab:hover {
    color: var(--fg);
  }
  .tab.active {
    border-bottom-color: var(--accent);
    color: var(--fg-strong);
  }
</style>
