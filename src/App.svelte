<script lang="ts">
  // Layout and wiring. State and its loading live in src/lib/state/; this
  // file creates those objects, connects them and lays out the window.
  import { onMount } from 'svelte';
  import { api, type Entry, type PlaybookView, type StepView } from '$lib/api';
  import type { EntryAction } from '$lib/components/app/FileTree.svelte';
  import Editor from '$lib/components/editor/Editor.svelte';
  import Modal from '$lib/components/common/Modal.svelte';
  import BoxHeader from '$lib/components/box/BoxHeader.svelte';
  import BoxForm from '$lib/components/box/BoxForm.svelte';
  import BoxInfo from '$lib/components/box/BoxInfo.svelte';
  import ConfirmDelete from '$lib/components/common/ConfirmDelete.svelte';
  import QuickLog from '$lib/components/box/QuickLog.svelte';
  import ImportScan from '$lib/components/box/ImportScan.svelte';
  import PlaybookPanel from '$lib/components/box/PlaybookPanel.svelte';
  import CoveragePanel, { untriedCount } from '$lib/components/box/CoveragePanel.svelte';
  import AddService from '$lib/components/box/AddService.svelte';
  import RetroLessons from '$lib/components/box/RetroLessons.svelte';
  import Findings from '$lib/components/box/Findings.svelte';
  import GettingStarted from '$lib/components/app/GettingStarted.svelte';
  import SideTabs, { type SideTab } from '$lib/components/box/SideTabs.svelte';
  import LootPanel from '$lib/components/box/LootPanel.svelte';
  import ExportDialog from '$lib/components/box/ExportDialog.svelte';
  import Backlinks from '$lib/components/app/Backlinks.svelte';
  import Palette from '$lib/components/app/Palette.svelte';
  import Summary from '$lib/components/app/summary/Summary.svelte';
  import Drill from '$lib/components/app/drill/Drill.svelte';
  import Effects from '$lib/components/fx/Effects.svelte';
  import Settings from '$lib/components/fx/Settings.svelte';
  import { fx, setFx } from '$lib/components/fx/prefs.svelte';
  import Sidebar from '$lib/components/app/Sidebar.svelte';
  import StatusBar from '$lib/components/app/StatusBar.svelte';
  import Welcome from '$lib/components/app/Welcome.svelte';
  import { paletteCommands } from '$lib/components/app/palette';
  import { BOXES_DIR, canDelete, WELCOME_NOTE } from '$lib/core/paths';
  import { startupMark } from '$lib/core/startup';
  import { shortcutHandler, isHelpKey } from '$lib/components/app/shortcuts';
  import ShortcutSheet from '$lib/components/app/ShortcutSheet.svelte';
  import { Ui } from '$lib/state/ui.svelte';
  import { Workspace } from '$lib/state/workspace.svelte';
  import { BoxState } from '$lib/state/box.svelte';
  import { GuideState } from '$lib/state/guide.svelte';
  import { LessonsState } from '$lib/state/lessons.svelte';
  import { DrillState } from '$lib/state/drill.svelte';
  import { LootState } from '$lib/state/loot.svelte';
  import { BacklinksState } from '$lib/state/backlinks.svelte';
  import { InboxState } from '$lib/state/inbox.svelte';

  const ui = new Ui();
  const ws = new Workspace(ui);
  const boxes = new BoxState(ws, ui);
  const guide = new GuideState(ws, ui, boxes);
  const lessons = new LessonsState(ws, ui, boxes, guide);
  const drill = new DrillState(ws, ui);
  const loot = new LootState(ws, ui, boxes);
  const backlinks = new BacklinksState(ws);
  const inbox = new InboxState(ws);

  let sidebar = $state<{ startCreate: (kind: 'note' | 'folder') => Promise<void> }>();
  let effects = $state<{ celebrate: (kind: 'user' | 'root', name: string) => void }>();

  // ---- Wiring between the state objects ----

  const startCreate = (kind: 'note' | 'folder') => void sidebar?.startCreate(kind);

  function openImport() {
    if (boxes.box) ui.open('import');
    else ui.showFlash('Open a box to import a scan into it');
  }

  function closeImport() {
    ui.close();
    void inbox.poll(); // the inbox may have been set or changed in the dialog
  }

  function openLog(initial?: typeof ui.logInitial) {
    ui.logInitial = initial;
    if (boxes.box) ui.open('log');
    else ui.showFlash(ws.boxName ? 'Fix box.md before logging' : 'Open a box to log to its timeline');
  }

  /** The Summary or Drill view in the main pane (pending edits are saved first). */
  async function openView(view: 'summary' | 'drill' | 'findings') {
    await ws.flush();
    ui.view = view;
  }
  const openSummary = () => openView('summary');

  /** A tree row's hover icon. */
  function entryAction(action: EntryAction, e: Entry) {
    if (action === 'info' && e.kind === 'dir' && e.isBox) {
      ui.infoBox = e.name;
      ui.open('box-info');
    } else if (action === 'properties' && e.kind === 'dir' && e.isBox) void boxes.openEdit(e.path);
    else if (action === 'delete') ui.confirmDelete(e.path, e.kind === 'file' ? 'note' : e.isBox ? 'box' : 'folder');
  }

  /** "Report as a finding" on a found step: the box's report, form prefilled. */
  function reportStep(p: PlaybookView, step: StepView) {
    ui.findingDraft = {
      title: '',
      severity: null,
      control: '',
      technique: null,
      source: `step ${step.key}`,
      evidence: `Found while working through ${p.title}: ${step.ask}`,
    };
    void openView('findings');
  }

  /** A playbook step marked "found": record it, then log what you found. */
  async function stepFound(step: StepView) {
    await guide.setStepState(step, 'found');
    openLog({ kind: 'lead', text: `${step.ask}\n\n` });
  }

  const commands = $derived(
    paletteCommands({
      box: boxes.box,
      notePath: ws.note?.path ?? null,
      targetDir: ws.targetDir,
      confirmDelete: (p, kind) => ui.confirmDelete(p, kind),
      fx,
      open: (d) => ui.open(d),
      openNote: (p) => void ws.openNote(p),
      startCreate,
      toggleSide: () => ui.toggleSide(),
      openSummary: () => void openSummary(),
      openDrill: () => void openView('drill'),
      openFindings: () => void openView('findings'),
      openShortcuts: () => ui.open('shortcuts'),
      pickVault: () => void ws.pickVault(),
      seed: () => void guide.seed(),
      addHints: () => void guide.addStarterHints(),
      refreshWelcome: () => void guide.refreshWelcome(),
      importScan: openImport,
      log: () => openLog(),
      setTheme: (theme) => setFx({ theme }),
      setEffects: (on) => setFx({ effects: on }),
    }),
  );

  /** "?" anywhere you aren't typing opens the shortcut sheet. */
  function onHelpKey(e: KeyboardEvent) {
    if (ws.vault && !ui.dialog && isHelpKey(e)) {
      e.preventDefault();
      ui.open('shortcuts');
    }
  }

  const onKeydown = shortcutHandler(() => !!ws.vault && !ui.dialog, {
    newNote: () => startCreate('note'),
    newFolder: () => startCreate('folder'),
    openVault: () => void ws.pickVault(),
    newBox: () => ui.open('new-box'),
    log: () => openLog(),
    importScan: openImport,
    toggleSide: () => ui.toggleSide(),
    palette: () => ui.open('palette'),
    settings: () => ui.open('settings'),
  });

  onMount(() => {
    // Rust asks us to flush pending edits before the window closes.
    (window as unknown as { __htbFlushAndClose: () => Promise<void> }).__htbFlushAndClose = async () => {
      try {
        await ws.flush();
      } finally {
        await api.closeWindow();
      }
    };
    const onHide = () => {
      if (document.visibilityState === 'hidden') void ws.flush();
    };
    document.addEventListener('visibilitychange', onHide);
    window.addEventListener('keydown', onKeydown, { capture: true });
    window.addEventListener('keydown', onHelpKey);
    // Two frames after the vault is in state, so the mark lands after the paint.
    void ws.start().then(() => requestAnimationFrame(() => requestAnimationFrame(() => startupMark('painted'))));
    return () => {
      document.removeEventListener('visibilitychange', onHide);
      window.removeEventListener('keydown', onKeydown, { capture: true });
      window.removeEventListener('keydown', onHelpKey);
    };
  });

  // Shorthands for the markup.
  const box = $derived(boxes.box);
  const note = $derived(ws.note);

  /** The side panel's tabs for a box: Lessons only on the retro, Links only when something links here. */
  const sideTabs = $derived.by((): SideTab[] => {
    const g = guide.guide;
    if (!g) return [];
    const todo = g.playbooks.reduce((n, p) => n + p.steps.filter((s) => s.state === 'todo').length, 0);
    const pending = lessons.lessons?.lessons.filter((l) => !l.addedTo).length ?? 0;
    return [
      { id: 'guide', label: 'Guide', count: todo, hint: 'steps to do here' },
      { id: 'coverage', label: 'Not tried', count: untriedCount(g.coverage), hint: 'untried steps on this box' },
      ...(lessons.lessons ? [{ id: 'lessons', label: 'Lessons', count: pending, hint: 'lessons to add to a playbook' }] : []),
      ...(backlinks.links.length ? [{ id: 'links', label: 'Links', count: backlinks.links.length, hint: 'notes link here' }] : []),
    ];
  });
  /** The remembered tab, or the guide when that tab isn't offered here. */
  const sideTab = $derived(sideTabs.some((t) => t.id === ui.sideTab) ? ui.sideTab : 'guide');
</script>

<Effects bind:this={effects} {box} ready={!ws.starting} vaultName={ws.vault?.name ?? null} />

{#if ws.starting}
  <div class="layout">
    <Sidebar vaultName={null} tree={[]} expanded={ws.expanded} activePath={null} targetDir=""
      onpickvault={() => {}} onnewbox={() => {}} view="note" onsummary={() => {}} ondrill={() => {}} drillDue={0} onsettings={() => {}}
      oncreate={() => {}} onopen={() => {}} onselectdir={() => {}} onaction={() => {}} />
    <section class="main">
      <div class="empty"></div>
      <StatusBar hints={['Opening vault…']} />
    </section>
  </div>
{:else if !ws.vault}
  <Welcome error={ui.error} onpick={() => ws.pickVault()} />
{:else}
  <div class="layout">
    <Sidebar
      bind:this={sidebar}
      bind:targetDir={ws.targetDir}
      vaultName={ws.vault.name}
      tree={ws.tree}
      expanded={ws.expanded}
      activePath={ui.view === 'note' ? (note?.path ?? null) : null}
      onpickvault={() => ws.pickVault()}
      onnewbox={() => ui.open('new-box')}
      view={ui.view}
      onsummary={openSummary}
      ondrill={() => openView('drill')}
      drillDue={drill.due}
      onsettings={() => ui.open('settings')}
      oncreate={(kind, name) => void ws.createEntry(kind, name)}
      onopen={(p) => ws.openNote(p)}
      onselectdir={(p, isBox) => ws.selectDir(p, isBox)}
      onaction={entryAction}
    />

    <section class="main">
      {#if ui.view === 'summary'}
        <Summary onopen={(p) => void ws.openNote(p)} />
      {:else if ui.view === 'drill'}
        <Drill onopen={(p) => void ws.openNote(p)} ongraded={() => void ws.refresh()} />
      {:else}
      {#if box}
        <BoxHeader
          {box}
          activePath={note?.path ?? null}
          findingsOpen={ui.view === 'findings'}
          onfindings={() => openView('findings')}
          onopen={(p) => ws.openNote(p)}
          onupdate={(patch) => boxes.updateFromHeader(patch)}
          onedit={() => ui.open('edit-box')}
          ondelete={() => ui.open('delete-box')}
          onlog={() => openLog()}
          onimport={openImport}
          onaddservice={() => ui.open('add-service')}
          onexport={() => ui.open('export')}
          inboxCount={inbox.count}
          guideOpen={ui.sideOpen}
          ontoggleguide={() => ui.toggleSide()}
        />
      {:else if boxes.error}
        <div class="box-error">
          <span><b>{ws.boxName}</b>: box.md can't be read: {boxes.error}</span>
          <button class="bar-delete" onclick={() => ui.confirmDelete(`${BOXES_DIR}/${ws.boxName}`, 'folder')}>Delete folder</button>
        </div>
      {/if}

      {#if ui.view === 'findings' && box}
        <Findings
          name={box.meta.name}
          bind:draft={ui.findingDraft}
          onopen={(p) => void ws.openNote(p)}
          onchanged={() => void ws.refresh()}
        />
      {:else if note}
        {#if !box}
          <div class="crumbs">
            <span>{note.path.replace(/\.md$/i, '')}</span>
            {#if canDelete(note.path)}
              <button class="bar-delete" onclick={() => ui.confirmDelete(note.path, 'note')}>Delete</button>
            {/if}
          </div>
        {/if}
        <div class="editor-wrap">
          {#if loot.isOpen && loot.loot && !loot.raw}
            <!-- Loot opens masked; the raw file (secrets in plain text) is one click away. -->
            <div class="editor-col loot-main">
              <div class="loot-wrap">
                <LootPanel loot={loot.loot} onsave={(l) => loot.save(l)} />
                <button class="raw-toggle" onclick={() => (loot.raw = true)}>Edit raw markdown (shows secrets)</button>
              </div>
            </div>
          {:else}
            <div class="editor-col">
              {#if note.path === WELCOME_NOTE}<GettingStarted />{/if}
              <div class="editor-host">
                <Editor
                  bind:this={ws.editor}
                  {note}
                  save={ws.save}
                  onstatus={(s) => (ws.status = s)}
                  onlink={(t) => ws.followLink(t)}
                  linkTargets={() => ws.linkNames}
                />
              </div>
            </div>
          {/if}
          {#if ui.sideOpen && ((loot.isOpen ? loot.raw && loot.loot : box && guide.guide) || backlinks.links.length)}
            <aside class="side" aria-label="Side panel">
              {#if loot.isOpen && loot.loot && loot.raw}
                <LootPanel loot={loot.loot} onsave={(l) => loot.save(l)} />
                <button class="raw-toggle" onclick={() => (loot.raw = false)}>Back to masked view</button>
              {:else if box && guide.guide && !loot.isOpen}
                {@const g = guide.guide}
                <SideTabs tabs={sideTabs} active={sideTab} onselect={(id) => ui.selectSideTab(id)}>
                  {#if sideTab === 'lessons' && lessons.lessons}
                    <RetroLessons lessons={lessons.lessons} onpromote={(t, p, s) => lessons.promote(t, p, s)} />
                  {:else if sideTab === 'coverage'}
                    <CoveragePanel coverage={g.coverage} onopen={(p) => ws.openNote(p)} />
                  {:else if sideTab === 'links'}
                    <Backlinks links={backlinks.links} onopen={(p) => ws.openNote(p)} />
                  {:else}
                    <PlaybookPanel
                      guide={g}
                      phase={box.meta.phase}
                      onstate={(s, state) => guide.setStepState(s, state)}
                      onfound={stepFound}
                      onreport={reportStep}
                      onsavecmd={(p, s, cmd) => guide.saveCommand(p, s, cmd)}
                      onhint={(s) => guide.revealHint(s)}
                      onopenref={(id) => guide.openReference(id)}
                      onopen={(p) => ws.openNote(p)}
                      onseed={() => guide.seed()}
                    />
                  {/if}
                </SideTabs>
              {:else if backlinks.links.length}
                <Backlinks links={backlinks.links} onopen={(p) => ws.openNote(p)} />
              {/if}
            </aside>
          {/if}
        </div>
      {:else}
        <div class="empty">
          <p>Select a note, press <kbd>Ctrl</kbd>+<kbd>N</kbd> for a new note, or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>B</kbd> for a new box.</p>
        </div>
      {/if}
      {/if}
      <StatusBar
        error={ui.error}
        flash={ui.flash}
        ondismiss={() => (ui.error = null)}
        hints={box ? ['Ctrl+K search', 'Ctrl+L log'] : ['Ctrl+K search']}
        status={note ? ws.status : null}
      />
    </section>
  </div>

  {#if ui.dialog === 'shortcuts'}
    <Modal title="Keyboard shortcuts" width={720} onclose={() => ui.close()}>
      <ShortcutSheet />
    </Modal>
  {:else if ui.dialog === 'settings'}
    <Modal title="Theme & effects" width={460} onclose={() => ui.close()}>
      <Settings onpreview={(k) => effects?.celebrate(k, box?.meta.name ?? 'Preview')} />
    </Modal>
  {:else if ui.dialog === 'export' && box}
    <Modal title="Export {box.meta.name} writeup" width={720} onclose={() => ui.close()}>
      <ExportDialog
        {box}
        onmarkretired={async () => {
          const err = await boxes.update({ retired: true });
          if (err) ui.error = err;
        }}
        onsaved={(p) => {
          ui.close();
          ui.showFlash(`Writeup saved to ${p}`);
        }}
        oncancel={() => ui.close()}
      />
    </Modal>
  {:else if ui.dialog === 'palette'}
    <Modal title="Go to" width={640} onclose={() => ui.close()}>
      <Palette notes={ws.notes} {commands} onopen={(p) => ws.openNote(p)} onclose={() => ui.close()} />
    </Modal>
  {:else if ui.dialog === 'new-box'}
    <Modal title="New box" onclose={() => ui.close()}>
      <BoxForm mode="new" onsubmit={(v) => boxes.create(v)} oncancel={() => ui.close()} />
    </Modal>
  {:else if ui.dialog === 'edit-box' && box}
    <Modal title="Edit {box.meta.name}" onclose={() => ui.close()}>
      <BoxForm mode="edit" initial={box.meta} onsubmit={(v) => boxes.saveForm(v)} oncancel={() => ui.close()} />
    </Modal>
  {:else if ui.dialog === 'delete-box' && box}
    <Modal title="Delete box" width={460} onclose={() => ui.close()}>
      <ConfirmDelete
        name={box.meta.name}
        kind="box"
        onconfirm={() => boxes.delete()}
        oncancel={() => ui.close()}
      />
    </Modal>
  {:else if ui.dialog === 'box-info' && ui.infoBox}
    <Modal title="{ui.infoBox} at a glance" width={640} onclose={() => ui.close()}>
      <BoxInfo
        name={ui.infoBox}
        onopen={(p) => {
          ui.close();
          void ws.openNote(p);
        }}
      />
    </Modal>
  {:else if ui.dialog === 'delete-entry' && ui.deleteTarget}
    {@const t = ui.deleteTarget}
    <Modal title="Delete {t.kind}" width={460} onclose={() => ui.close()}>
      <ConfirmDelete
        name={t.kind === 'box' ? t.path.slice(t.path.lastIndexOf('/') + 1) : t.path.replace(/\.md$/i, '')}
        kind={t.kind}
        onconfirm={() => ws.deleteEntry(t.path)}
        oncancel={() => ui.close()}
      />
    </Modal>
  {:else if ui.dialog === 'log' && box}
    <Modal title="Log to {box.meta.name} timeline" width={640} onclose={() => ui.close()}>
      <QuickLog phase={box.meta.phase} initial={ui.logInitial} onsubmit={(k, t) => boxes.log(k, t)} oncancel={() => ui.close()} />
    </Modal>
  {:else if ui.dialog === 'add-service' && box}
    <Modal title="Add a service to {box.meta.name}" width={620} onclose={() => ui.close()}>
      <AddService existing={box.services} onadd={(port, proto, name) => boxes.addService(port, proto, name)} oncancel={() => ui.close()} />
    </Modal>
  {:else if ui.dialog === 'import' && box}
    <Modal title="Import into {box.meta.name}" width={680} onclose={closeImport}>
      <ImportScan
        boxName={box.meta.name}
        boxIp={box.meta.ip}
        services={box.services}
        onimported={async (r) => {
          await boxes.imported(r);
          void inbox.poll();
        }}
        onevidence={async (r) => {
          await boxes.addedEvidence(r);
          void inbox.poll();
        }}
        oncancel={closeImport}
      />
    </Modal>
  {/if}
{/if}

<style>

  /* One row exactly the window's height: without minmax(0, …) the row grows
     to fit its content and the body (overflow: hidden) clips the rest, so
     panels stretched instead of scrolling. Each pane scrolls on its own. */
  .layout {
    display: grid;
    grid-template-columns: 260px 1fr;
    grid-template-rows: minmax(0, 1fr);
    height: 100%;
    overflow: hidden;
  }

  .main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .crumbs {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 16px;
    color: var(--muted);
    font-size: 12.5px;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .crumbs span,
  .box-error span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .bar-delete {
    flex-shrink: 0;
    padding: 2px 10px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .bar-delete:hover {
    border-color: var(--danger);
    color: var(--danger);
  }
  .box-error {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
    background: rgba(255, 92, 92, 0.08);
    color: var(--danger);
    font-size: 13px;
  }
  .loot-main {
    overflow: auto;
  }
  .loot-wrap {
    max-width: 640px;
    margin: 0 auto;
    padding: 12px 0 40px;
  }
  .raw-toggle {
    display: block;
    margin: 12px auto;
    padding: 5px 12px;
    border: 1px dashed var(--border);
    border-radius: 5px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .raw-toggle:hover {
    border-color: var(--danger);
    color: var(--fg);
  }
  .side {
    width: 360px;
    flex-shrink: 0;
    min-height: 0;
    overflow: auto;
    border-left: 1px solid var(--border);
    background: var(--panel);
  }
  .editor-col {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .editor-host {
    flex: 1;
    min-height: 0;
  }
  .editor-wrap {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  .empty {
    flex: 1;
    display: grid;
    place-items: center;
    padding: 24px;
    color: var(--muted);
    text-align: center;
  }
</style>
