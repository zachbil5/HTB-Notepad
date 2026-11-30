<script lang="ts">
  // The box header: title, badges and actions, then the target chips, the
  // phase stepper and the note tabs. The everyday actions (import, log, the
  // guide) are buttons; the rest sit in the "⋯" menu so the header stays calm.
  import type { BoxPatch, BoxView } from '$lib/api';
  import { fx } from '$lib/components/fx/prefs.svelte';
  import Menu from '$lib/components/common/Menu.svelte';
  import BoxChips from './BoxChips.svelte';
  import BoxTabs from './BoxTabs.svelte';
  import PhaseStepper from './PhaseStepper.svelte';

  interface Props {
    box: BoxView;
    activePath: string | null;
    findingsOpen: boolean;
    onfindings: () => void;
    onopen: (path: string) => void;
    onupdate: (patch: BoxPatch) => void;
    onedit: () => void;
    /** Opens the "Are you sure?" dialog; nothing is deleted from here. */
    ondelete: () => void;
    onlog: () => void;
    onimport: () => void;
    onaddservice: () => void;
    onexport: () => void;
    /** Importable files waiting in the shared-folder inbox. */
    inboxCount: number;
    guideOpen: boolean;
    ontoggleguide: () => void;
  }

  let {
    box,
    activePath,
    findingsOpen,
    onfindings,
    onopen,
    onupdate,
    onedit,
    ondelete,
    onlog,
    onimport,
    onaddservice,
    onexport,
    inboxCount,
    guideOpen,
    ontoggleguide,
  }: Props = $props();
  const m = $derived(box.meta);
  const when = (iso: string | null) => (iso ? new Date(iso).toLocaleString() : '');
</script>

<section class="box">
  <div class="title-row">
    <h1>{m.name}</h1>
    <span class="badge">{m.os}</span>
    <span class="badge diff" style:--diff="var(--diff-{m.difficulty})">{m.difficulty}</span>
    <span class="badge">{m.profile}</span>
    {#if m.retired}<span class="badge">retired</span>{/if}
    {#if fx.effects && m.rootOwned}<span class="pwned" title="Root owned {when(m.rootOwned)}">PWNED</span>{/if}
    <span class="spacer"></span>
    <button class="btn" title="Import nmap output (Ctrl+I)" onclick={onimport}>
      ⇩ Import scan{#if inboxCount}<span class="badge-count">{inboxCount}</span>{/if}
    </button>
    <button class="btn" title="Log to timeline (Ctrl+L)" onclick={onlog}>✎ Log</button>
    <button class="btn" class:on={guideOpen} title="Toggle the side panel (Ctrl+G)" onclick={ontoggleguide}>☰ Guide</button>
    <Menu
      label="More box actions"
      items={[
        { label: '＋ Add a service', title: 'Add a service without a scan', run: onaddservice },
        { label: 'Edit box details', run: onedit },
        { label: '⇪ Export writeup', title: 'A redacted writeup (retired boxes only)', run: onexport },
        { label: 'Delete box…', title: 'Asks first', danger: true, run: ondelete },
      ]}
    />
  </div>

  <BoxChips meta={m} hostsCmd={box.hostsCmd} {onedit} />
  <PhaseStepper meta={m} {onupdate} />
  <BoxTabs {box} {activePath} {onopen} {findingsOpen} {onfindings} />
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
  .diff {
    border-color: color-mix(in srgb, var(--diff) 40%, transparent);
    color: var(--diff, var(--muted));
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
  .btn:hover,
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
</style>
