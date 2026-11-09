<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import {
    api,
    errorMessage,
    flattenNotes,
    type Backlink,
    type Loot,
    type BoxPatch,
    type BoxView,
    type Entry,
    type Guide,
    type ImportResult,
    type LogKind,
    type PlaybookView,
    type StepState,
    type StepView,
    type VaultInfo,
  } from './lib/api';
  import { TECHNIQUES_DIR, TECHNIQUE_TEMPLATE, boxNotesPath, boxOf } from './lib/paths';
  import { FLASH_MS, INBOX_POLL_MS } from './lib/timings';
  import FileTree from './lib/FileTree.svelte';
  import Editor, { type Note, type SaveStatus } from './lib/Editor.svelte';
  import Modal from './lib/Modal.svelte';
  import BoxHeader from './lib/box/BoxHeader.svelte';
  import BoxForm, { type BoxFormValues } from './lib/box/BoxForm.svelte';
  import QuickLog from './lib/box/QuickLog.svelte';
  import ImportScan from './lib/box/ImportScan.svelte';
  import PlaybookPanel from './lib/box/PlaybookPanel.svelte';
  import LootPanel from './lib/box/LootPanel.svelte';
  import Backlinks from './lib/Backlinks.svelte';
  import Palette, { type PaletteCommand } from './lib/Palette.svelte';
  import ProgressView from './lib/ProgressView.svelte';
  import ExportDialog from './lib/box/ExportDialog.svelte';
  import Capture from './lib/fx/Capture.svelte';
  import Boot from './lib/fx/Boot.svelte';
  import Settings from './lib/fx/Settings.svelte';
  import { THEMES, animate, fx, motionOK, setFx } from './lib/fx/prefs.svelte';

  let vault = $state<VaultInfo | null>(null);
  let tree = $state<Entry[]>([]);
  let note = $state<Note | null>(null);
  let targetDir = $state('');
  let status = $state<SaveStatus>('saved');
  let error = $state<string | null>(null);
  let flash = $state<string | null>(null);
  let starting = $state(true);
  let creating = $state<'note' | 'folder' | null>(null);
  let newName = $state('');
  let nameInput = $state<HTMLInputElement>();
  let editor = $state<{ flush: () => Promise<void> }>();
  let dialog = $state<'new-box' | 'edit-box' | 'log' | 'import' | 'palette' | 'progress' | 'export' | 'settings' | null>(null);
  let logInitial = $state<{ kind: LogKind; text: string } | undefined>();
  let guide = $state<Guide | null>(null);
  let guideOpen = $state(readPref('guideOpen', true));
  let inboxCount = $state(0);
  /** An inbox folder is configured; only then is it polled. */
  let inboxSet = $state(false);
  let backlinks = $state<Backlink[]>([]);
  let loot = $state<Loot | null>(null);
  /** Show loot.md in the editor (unmasked) instead of the masked loot view. */
  let lootRaw = $state(false);

  const notes = $derived(flattenNotes(tree));
  const linkNames = $derived([...new Set(notes.map((n) => n.name))].sort((a, b) => a.localeCompare(b)));
  let box = $state<BoxView | null>(null);
  let boxError = $state<string | null>(null);
  const isLoot = $derived(!!box && note?.path === box.loot);
  const expanded = new SvelteSet<string>();

  // ---- Effects layer (all optional; nothing runs while idle) ----

  let booting = $state(fx.boot && motionOK());
  let capture = $state<{ id: number; kind: 'user' | 'root'; box: string } | null>(null);

  function celebrate(kind: 'user' | 'root', name: string) {
    if (animate()) capture = { id: Date.now(), kind, box: name };
  }

  // Celebrate a milestone flipping to owned on the open box, however it got
  // there (header click, loot flag auto-tick, or a hand edit of box.md).
  let lastOwn: { name: string; user: boolean; root: boolean } | null = null;
  $effect(() => {
    if (!box) return;
    const cur = { name: box.meta.name, user: !!box.meta.userOwned, root: !!box.meta.rootOwned };
    const prev = lastOwn;
    lastOwn = cur;
    if (!prev || prev.name !== cur.name) return;
    const kind = cur.root && !prev.root ? 'root' : cur.user && !prev.user ? 'user' : null;
    if (kind) untrack(() => celebrate(kind, cur.name));
  });

  // Per-viewer UI preferences only; never vault data.
  function readPref(key: string, fallback: boolean): boolean {
    try {
      const v = localStorage.getItem(key);
      return v === null ? fallback : v === '1';
    } catch {
      return fallback;
    }
  }
  function writePref(key: string, v: boolean) {
    try {
      localStorage.setItem(key, v ? '1' : '0');
    } catch {
      /* storage unavailable: preference just isn't remembered */
    }
  }

  /** The box the open note belongs to drives the box header. */
  const boxName = $derived(boxOf(note?.path));

  const parentOf = (p: string) => (p.includes('/') ? p.slice(0, p.lastIndexOf('/')) : '');
  const fail = (e: unknown) => (error = errorMessage(e));

  let flashTimer: ReturnType<typeof setTimeout> | undefined;
  function showFlash(msg: string) {
    flash = msg;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (flash = null), FLASH_MS);
  }

  async function refresh() {
    tree = await api.listTree();
  }

  async function loadBox(name: string | null) {
    if (!name) {
      box = null;
      boxError = null;
      return;
    }
    try {
      const v = await api.getBox(name);
      if (boxName === name) [box, boxError] = [v, null];
    } catch (e) {
      if (boxName === name) [box, boxError] = [null, errorMessage(e)];
    }
  }

  $effect(() => {
    const name = boxName;
    untrack(() => void loadBox(name));
  });

  async function useVault(info: VaultInfo | null) {
    if (!info) return;
    vault = info;
    note = null;
    targetDir = '';
    expanded.clear();
    await refresh();
    void pollInbox();
    if (info.scaffolded) await openNote('Welcome.md');
  }

  async function pickVault() {
    try {
      await editor?.flush();
      await useVault(await api.pickVault());
    } catch (e) {
      fail(e);
    }
  }

  async function openNote(path: string) {
    try {
      if (note?.path === path) return;
      await editor?.flush();
      const text = await api.readNote(path);
      note = { path, text };
      status = 'saved';
      targetDir = parentOf(path);
      for (let p = targetDir; p; p = parentOf(p)) expanded.add(p);
    } catch (e) {
      fail(e);
    }
  }

  async function selectDir(path: string, isBox: boolean) {
    targetDir = path;
    if (isBox) {
      expanded.add(path);
      await openNote(`${path}/box.md`);
    } else if (expanded.has(path)) {
      expanded.delete(path);
    } else {
      expanded.add(path);
    }
  }

  async function startCreate(kind: 'note' | 'folder') {
    creating = kind;
    newName = '';
    await tick();
    nameInput?.focus();
  }

  async function submitCreate() {
    const kind = creating;
    const name = newName.trim();
    creating = null;
    if (!kind || !name) return;
    try {
      if (targetDir) expanded.add(targetDir);
      if (kind === 'note') {
        const path = await api.createNote(targetDir, name);
        await refresh();
        await openNote(path);
      } else {
        const path = await api.createFolder(targetDir, name);
        expanded.add(path);
        targetDir = path;
        await refresh();
      }
    } catch (e) {
      fail(e);
    }
  }

  async function save(path: string, text: string) {
    try {
      await api.writeNote(path, text);
      // Hand edits to box.md frontmatter should show up in the header,
      // including recovering from a previously broken box.md.
      if (boxName && path === boxNotesPath(boxName)) void loadBox(boxName);
      // Edited a playbook, profile or this note's step progress by hand: refresh the guide.
      if (guide && (path.startsWith('playbooks/') || path.startsWith('profiles/') || path === guide.stateNote)) {
        void loadGuide();
      }
    } catch (e) {
      fail(e);
      throw e;
    }
  }

  /**
   * Run a backend change that rewrites vault files. Pending editor edits are
   * saved first, and the open note is reloaded if the change touched it.
   */
  async function mutate<T>(op: () => Promise<T>, touched: string[]): Promise<T> {
    await editor?.flush();
    const result = await op();
    if (note && touched.includes(note.path)) note = { path: note.path, text: await api.readNote(note.path) };
    return result;
  }

  async function updateBox(patch: BoxPatch): Promise<string | null> {
    if (!box) return 'no box open';
    const b = box;
    try {
      box = await mutate(() => api.updateBox(b.meta.name, patch), [b.notes, b.timeline]);
      boxError = null;
      void loadGuide(); // phase, OS or variables may change which playbooks apply
      return null;
    } catch (e) {
      return errorMessage(e);
    }
  }

  async function onHeaderUpdate(patch: BoxPatch) {
    const err = await updateBox(patch);
    if (err) error = err;
    else if (patch.phase === 'retro' && box?.retro) {
      await openNote(box.retro);
      showFlash('Retrospective ready: your numbers are filled in');
    } else if (patch.phase) showFlash(`Phase → ${patch.phase}`);
    else if (patch.userOwned || patch.rootOwned) showFlash(`${patch.userOwned ? 'User' : 'Root'} owned ◆`);
  }

  async function saveBoxForm(v: BoxFormValues): Promise<string | null> {
    const err = await updateBox({
      ip: v.ip,
      domain: v.domain,
      hosts: v.hosts,
      os: v.os,
      difficulty: v.difficulty,
      profile: v.profile,
      retired: v.retired,
      vars: v.vars,
    });
    if (!err) dialog = null;
    return err;
  }

  async function createBox(v: BoxFormValues): Promise<string | null> {
    try {
      await editor?.flush();
      const created = await api.createBox(v);
      dialog = null;
      await refresh();
      await openNote(created.notes);
      showFlash(`Box ${created.meta.name} created`);
      return null;
    } catch (e) {
      return errorMessage(e);
    }
  }

  async function logEntry(kind: LogKind, text: string): Promise<boolean> {
    if (!box) return false;
    const b = box;
    try {
      await mutate(() => api.appendTimeline(b.meta.name, kind, text), [b.timeline]);
      dialog = null;
      showFlash('Logged to timeline');
      return true;
    } catch (e) {
      fail(e);
      return false;
    }
  }

  // ---- Playbook guide ----

  async function loadGuide() {
    const name = boxName;
    const path = note?.path;
    if (!name || !path) {
      guide = null;
      return;
    }
    try {
      const g = await api.getGuide(name, path);
      if (boxName === name && note?.path === path) guide = g;
    } catch {
      guide = null; // box.md errors are already shown by the header
    }
  }

  $effect(() => {
    void [boxName, note?.path];
    untrack(() => void loadGuide());
  });

  async function setStepState(step: StepView, state: StepState) {
    if (!guide) return;
    const g = guide;
    try {
      await mutate(() => api.setStepState(g.stateNote, step.key, state), [g.stateNote]);
      await loadGuide();
    } catch (e) {
      fail(e);
    }
  }

  async function onStepFound(step: StepView) {
    await setStepState(step, 'found');
    logInitial = { kind: 'finding', text: `${step.ask}\n\n` };
    openLog();
  }

  async function saveStepCommand(p: PlaybookView, step: StepView, cmd: string): Promise<boolean> {
    try {
      await mutate(() => api.setStepCommand(p.id, step.id, cmd), [p.path]);
      await loadGuide();
      showFlash(cmd.trim() ? 'Command saved to playbook' : 'Command removed');
      return true;
    } catch (e) {
      fail(e);
      return false;
    }
  }

  async function openReference(id: string) {
    try {
      await api.openReference(id, boxName);
    } catch (e) {
      fail(e);
    }
  }

  async function seedPlaybooks() {
    try {
      const n = await api.seedPlaybooks();
      await refresh();
      await loadGuide();
      showFlash(`Added ${n} starter file${n === 1 ? '' : 's'} (playbooks + profiles)`);
    } catch (e) {
      fail(e);
    }
  }

  function toggleGuide() {
    guideOpen = !guideOpen;
    writePref('guideOpen', guideOpen);
  }

  // ---- Links, backlinks, loot ----

  async function loadBacklinks() {
    const path = note?.path;
    if (!path) {
      backlinks = [];
      return;
    }
    try {
      const r = await api.backlinks(path);
      if (note?.path === path) backlinks = r;
    } catch {
      backlinks = [];
    }
  }

  async function loadLoot() {
    if (!box || !isLoot) {
      loot = null;
      return;
    }
    const name = box.meta.name;
    try {
      const v = await api.getLoot(name);
      if (box?.meta.name === name) loot = v.loot;
    } catch (e) {
      fail(e);
    }
  }

  $effect(() => {
    void note?.path;
    untrack(() => void loadBacklinks());
  });

  $effect(() => {
    void [isLoot, box?.meta.name];
    untrack(() => {
      if (!isLoot) lootRaw = false; // always reopen loot masked
      void loadLoot();
    });
  });

  /** Follow [[target]]: open it, or create it as a technique note. */
  async function followLink(target: string) {
    try {
      await editor?.flush();
      const found = await api.resolveLink(target);
      if (found) return void (await openNote(found));
      if (target.includes('/')) return void showFlash(`No note at ${target}`);
      if (!tree.some((e) => e.kind === 'dir' && e.name === TECHNIQUES_DIR)) await api.createFolder('', TECHNIQUES_DIR);
      const path = await api.createNote(TECHNIQUES_DIR, target);
      // Body from templates/technique.md when it exists; otherwise create_note's "# Title".
      const template = await api.readNote(TECHNIQUE_TEMPLATE).catch(() => null);
      if (template) await api.writeNote(path, template.replaceAll('{{NAME}}', target.replace(/\.md$/i, '')));
      await refresh();
      await openNote(path);
      showFlash(`Created ${path}`);
    } catch (e) {
      fail(e);
    }
  }

  async function saveLoot(next: Loot): Promise<boolean> {
    if (!box) return false;
    const b = box;
    try {
      const v = await mutate(() => api.saveLoot(b.meta.name, next), [b.loot]);
      loot = v.loot;
      if (v.owned.length) {
        await loadBox(b.meta.name);
        showFlash(`${v.owned.map((o) => (o === 'user' ? 'User' : 'Root')).join(' + ')} owned ◆`);
      } else {
        showFlash('Loot saved');
      }
      return true;
    } catch (e) {
      fail(e);
      return false;
    }
  }

  const paletteCommands = $derived.by((): PaletteCommand[] => {
    const cmds: PaletteCommand[] = [
      { id: 'new-box', label: 'New box', hint: 'Ctrl+Shift+B', run: () => (dialog = 'new-box') },
      { id: 'new-note', label: 'New note', hint: 'Ctrl+N', run: () => void startCreate('note') },
      { id: 'new-folder', label: 'New folder', hint: 'Ctrl+Shift+N', run: () => void startCreate('folder') },
      { id: 'side', label: 'Toggle side panel', hint: 'Ctrl+G', run: toggleGuide },
      { id: 'progress', label: 'Progress & techniques', run: () => (dialog = 'progress') },
      { id: 'vault', label: 'Open another vault', hint: 'Ctrl+O', run: () => void pickVault() },
      { id: 'settings', label: 'Settings: theme & effects', hint: 'Ctrl+,', run: () => (dialog = 'settings') },
      {
        id: 'seed',
        label: 'Add missing starter files (playbooks, profiles, templates)',
        run: () => void seedPlaybooks(),
      },
      ...THEMES.filter((t) => t.id !== fx.theme).map((t) => ({
        id: `theme-${t.id}`,
        label: `Theme: ${t.label}`,
        run: () => setFx({ theme: t.id }),
      })),
      {
        id: 'effects',
        label: fx.effects ? 'Turn effects off' : 'Turn effects on',
        run: () => setFx({ effects: !fx.effects }),
      },
    ];
    if (box) {
      const b = box;
      cmds.unshift(
        { id: 'import', label: `Import scan into ${b.meta.name}`, hint: 'Ctrl+I', run: openImport },
        { id: 'log', label: `Log to ${b.meta.name} timeline`, hint: 'Ctrl+L', run: openFreshLog },
        { id: 'notes', label: `${b.meta.name}: notes`, run: () => void openNote(b.notes) },
        { id: 'timeline', label: `${b.meta.name}: timeline`, run: () => void openNote(b.timeline) },
        { id: 'loot', label: `${b.meta.name}: loot`, run: () => void openNote(b.loot) },
        { id: 'edit-box', label: `Edit ${b.meta.name} details`, run: () => (dialog = 'edit-box') },
        { id: 'export', label: `Export ${b.meta.name} writeup`, run: () => (dialog = 'export') },
        ...(b.retro ? [{ id: 'retro', label: `${b.meta.name}: retrospective`, run: () => void openNote(b.retro!) }] : []),
      );
    }
    return cmds;
  });

  // ---- Scan import ----

  function openImport() {
    if (box) dialog = 'import';
    else showFlash('Open a box to import a scan into it');
  }

  async function onImported(r: ImportResult) {
    dialog = null;
    if (!box) return;
    const b = box;
    await refresh();
    await loadBox(b.meta.name);
    if (note && (note.path === b.timeline || note.path === b.notes)) {
      note = { path: note.path, text: await api.readNote(note.path) };
    }
    await loadGuide();
    void pollInbox();
    showFlash(`Imported: ${r.created} new, ${r.updated} updated service${r.created + r.updated === 1 ? '' : 's'}`);
  }

  async function pollInbox() {
    try {
      const s = await api.listInbox();
      inboxSet = s.path !== null;
      inboxCount = s.files.filter((f) => !f.rejected).length;
    } catch {
      inboxCount = 0;
    }
  }

  function closeImport() {
    dialog = null;
    void pollInbox(); // the inbox may have been set or changed in the dialog
  }

  function openFreshLog() {
    logInitial = undefined;
    openLog();
  }

  function openLog() {
    if (box) dialog = 'log';
    else showFlash(boxName ? 'Fix box.md before logging' : 'Open a box to log to its timeline');
  }

  // Capture phase so app shortcuts win over editor bindings (e.g. Ctrl+L).
  function onKeydown(e: KeyboardEvent) {
    if (!(e.ctrlKey || e.metaKey) || e.altKey || !vault || dialog) return;
    const k = e.key.toLowerCase();
    const run = (fn: () => void) => {
      e.preventDefault();
      e.stopPropagation();
      fn();
    };
    if (k === 'n') run(() => void startCreate(e.shiftKey ? 'folder' : 'note'));
    else if (k === 'o' && !e.shiftKey) run(() => void pickVault());
    else if (k === 'b' && e.shiftKey) run(() => (dialog = 'new-box'));
    else if (k === 'l' && !e.shiftKey) run(openFreshLog);
    else if (k === 'i' && !e.shiftKey) run(openImport);
    else if (k === 'g' && !e.shiftKey) run(toggleGuide);
    else if ((k === 'k' || k === 'p') && !e.shiftKey) run(() => (dialog = 'palette'));
    else if (k === ',') run(() => (dialog = 'settings'));
  }

  onMount(() => {
    // Rust asks us to flush pending edits before the window closes.
    (window as unknown as { __htbFlushAndClose: () => Promise<void> }).__htbFlushAndClose = async () => {
      try {
        await editor?.flush();
      } finally {
        await api.closeWindow();
      }
    };
    const onHide = () => {
      if (document.visibilityState === 'hidden') void editor?.flush();
    };
    document.addEventListener('visibilitychange', onHide);
    window.addEventListener('keydown', onKeydown, { capture: true });

    // Light polling of the inbox folder (a directory listing every 5s while
    // visible), only once an inbox folder has been set.
    const poll = setInterval(() => {
      if (vault && inboxSet && document.visibilityState === 'visible') void pollInbox();
    }, INBOX_POLL_MS);

    api
      .openLastVault()
      .then(useVault)
      .catch(fail)
      .finally(() => (starting = false));

    return () => {
      clearInterval(poll);
      document.removeEventListener('visibilitychange', onHide);
      window.removeEventListener('keydown', onKeydown, { capture: true });
    };
  });

  const statusLabel: Record<SaveStatus, string> = {
    saved: 'Saved',
    unsaved: 'Unsaved',
    saving: 'Saving…',
    error: 'Save failed',
  };
</script>

{#if booting}
  <Boot ready={!starting} vaultName={vault?.name ?? null} ondone={() => (booting = false)} />
{/if}
{#if capture}
  {#key capture.id}
    <Capture kind={capture.kind} box={capture.box} ondone={() => (capture = null)} />
  {/key}
{/if}

{#if starting}
  <!-- Drawn at once while the first IPC round trip (isolation handshake) runs,
       so start-up shows the app's frame instead of a blank window. -->
  <div class="layout shell" aria-busy="true">
    <aside class="sidebar">
      <header><span class="skeleton name"></span></header>
      <div class="side-actions"><span class="skeleton bar"></span></div>
      <div class="tree">
        {#each [70, 55, 62, 48, 58] as w, i (i)}<span class="skeleton row" style:width="{w}%"></span>{/each}
      </div>
    </aside>
    <section class="main">
      <div class="empty"></div>
      <footer class="statusbar"><span class="hint">Opening vault…</span></footer>
    </section>
  </div>
{:else if !vault}
  <main class="welcome">
    <h1><span class="accent">HTB</span> Notepad</h1>
    <p>Pick a folder to use as your vault. An empty folder gets the standard layout (boxes, techniques, playbooks…).</p>
    <button class="primary" onclick={pickVault}>Open vault folder</button>
    <p class="hint">Keep the vault outside cloud-sync folders and never share it with the attack VM.</p>
    {#if error}<p class="error">{error}</p>{/if}
  </main>
{:else}
  <div class="layout">
    <aside class="sidebar">
      <header>
        <button class="vault-name" title="Open another vault (Ctrl+O)" onclick={pickVault}>{vault.name}</button>
        <div class="actions">
          <button title="New note (Ctrl+N)" aria-label="New note" onclick={() => startCreate('note')}>＋</button>
          <button title="New folder (Ctrl+Shift+N)" aria-label="New folder" onclick={() => startCreate('folder')}>▣</button>
        </div>
      </header>

      <div class="side-actions">
        <button class="new-box" title="New box (Ctrl+Shift+B)" onclick={() => (dialog = 'new-box')}>◆ New box</button>
        <button class="progress-btn" title="Progress & techniques" onclick={() => (dialog = 'progress')}>▤</button>
        <button class="progress-btn settings-btn" title="Theme & effects (Ctrl+,)" aria-label="Settings" onclick={() => (dialog = 'settings')}>⚙</button>
      </div>

      {#if creating}
        <form
          class="create"
          onsubmit={(e) => {
            e.preventDefault();
            void submitCreate();
          }}
        >
          <input
            bind:this={nameInput}
            bind:value={newName}
            placeholder={creating === 'note' ? 'Note name' : 'Folder name'}
            spellcheck="false"
            maxlength="200"
            onkeydown={(e) => e.key === 'Escape' && (creating = null)}
            onblur={() => (creating = null)}
          />
          <small>in /{targetDir}</small>
        </form>
      {/if}

      <nav class="tree">
        <button class="root" class:target={targetDir === ''} onclick={() => (targetDir = '')}>/</button>
        <FileTree
          entries={tree}
          {expanded}
          activePath={note?.path ?? null}
          {targetDir}
          onopen={openNote}
          onselectdir={selectDir}
        />
      </nav>
    </aside>

    <section class="main">
      {#if box}
        <BoxHeader
          {box}
          activePath={note?.path ?? null}
          onopen={openNote}
          onupdate={onHeaderUpdate}
          onedit={() => (dialog = 'edit-box')}
          onlog={openFreshLog}
          onimport={openImport}
          onexport={() => (dialog = 'export')}
          {inboxCount}
          {guideOpen}
          ontoggleguide={toggleGuide}
        />
      {:else if boxError}
        <div class="box-error">
          <b>{boxName}</b>: box.md can't be read: {boxError}
        </div>
      {/if}

      {#if note}
        {#if !box}<div class="crumbs">{note.path.replace(/\.md$/i, '')}</div>{/if}
        <div class="editor-wrap">
          {#if isLoot && loot && !lootRaw}
            <!-- Loot opens masked; the raw file (secrets in plain text) is one click away. -->
            <div class="editor-col loot-main">
              <div class="loot-wrap">
                <LootPanel {loot} onsave={saveLoot} />
                <button class="raw-toggle" onclick={() => (lootRaw = true)}>Edit raw markdown (shows secrets)</button>
              </div>
            </div>
          {:else}
            <div class="editor-col">
              <Editor
                bind:this={editor}
                {note}
                {save}
                onstatus={(s) => (status = s)}
                onlink={followLink}
                linkTargets={() => linkNames}
              />
            </div>
          {/if}
          {#if guideOpen && ((isLoot ? lootRaw && loot : box && guide) || backlinks.length)}
            <aside class="side" aria-label="Side panel">
              {#if isLoot && loot && lootRaw}
                <LootPanel {loot} onsave={saveLoot} />
                <button class="raw-toggle" onclick={() => (lootRaw = false)}>Back to masked view</button>
              {:else if box && guide && !isLoot}
                <PlaybookPanel
                  {guide}
                  phase={box.meta.phase}
                  onstate={setStepState}
                  onfound={onStepFound}
                  onsavecmd={saveStepCommand}
                  onopenref={openReference}
                  onopen={openNote}
                  onseed={seedPlaybooks}
                />
              {/if}
              {#if backlinks.length}
                <Backlinks links={backlinks} onopen={openNote} />
              {/if}
            </aside>
          {/if}
        </div>
      {:else}
        <div class="empty">
          <p>Select a note, press <kbd>Ctrl</kbd>+<kbd>N</kbd> for a new note, or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>B</kbd> for a new box.</p>
        </div>
      {/if}
      <footer class="statusbar">
        {#if error}
          <button class="error" title="Dismiss" onclick={() => (error = null)}>⚠ {error}</button>
        {:else if flash}
          <span class="flash">{flash}</span>
        {/if}
        <span class="spacer"></span>
        <span class="hint">Ctrl+K search</span>
        {#if box}<span class="hint">Ctrl+L log</span>{/if}
        {#if note}<span class="status {status}">{statusLabel[status]}</span>{/if}
      </footer>
    </section>
  </div>

  {#if dialog === 'settings'}
    <Modal title="Theme & effects" width={460} onclose={() => (dialog = null)}>
      <Settings onpreview={(k) => celebrate(k, box?.meta.name ?? 'Preview')} />
    </Modal>
  {:else if dialog === 'progress'}
    <Modal title="Progress" width={720} onclose={() => (dialog = null)}>
      <ProgressView
        onopen={(p) => {
          dialog = null;
          void openNote(p);
        }}
      />
    </Modal>
  {:else if dialog === 'export' && box}
    <Modal title="Export {box.meta.name} writeup" width={720} onclose={() => (dialog = null)}>
      <ExportDialog
        {box}
        onmarkretired={async () => {
          const err = await updateBox({ retired: true });
          if (err) error = err;
        }}
        onsaved={(p) => {
          dialog = null;
          showFlash(`Writeup saved to ${p}`);
        }}
        oncancel={() => (dialog = null)}
      />
    </Modal>
  {:else if dialog === 'palette'}
    <Modal title="Go to" width={640} onclose={() => (dialog = null)}>
      <Palette {notes} commands={paletteCommands} onopen={openNote} onclose={() => (dialog = null)} />
    </Modal>
  {:else if dialog === 'new-box'}
    <Modal title="New box" onclose={() => (dialog = null)}>
      <BoxForm mode="new" onsubmit={createBox} oncancel={() => (dialog = null)} />
    </Modal>
  {:else if dialog === 'edit-box' && box}
    <Modal title="Edit {box.meta.name}" onclose={() => (dialog = null)}>
      <BoxForm mode="edit" initial={box.meta} onsubmit={saveBoxForm} oncancel={() => (dialog = null)} />
    </Modal>
  {:else if dialog === 'log' && box}
    <Modal title="Log to {box.meta.name} timeline" width={640} onclose={() => (dialog = null)}>
      <QuickLog phase={box.meta.phase} initial={logInitial} onsubmit={logEntry} oncancel={() => (dialog = null)} />
    </Modal>
  {:else if dialog === 'import' && box}
    <Modal title="Import scan into {box.meta.name}" width={680} onclose={closeImport}>
      <ImportScan boxName={box.meta.name} boxIp={box.meta.ip} onimported={onImported} oncancel={closeImport} />
    </Modal>
  {/if}
{/if}

<style>
  .skeleton {
    display: block;
    height: 12px;
    border-radius: 4px;
    background: var(--hover);
  }
  .skeleton.name {
    width: 45%;
    height: 14px;
    margin: 7px 4px;
  }
  .skeleton.bar {
    flex: 1;
    height: 30px;
    border-radius: 6px;
  }
  .skeleton.row {
    margin: 10px 8px;
  }
  .welcome {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 24px;
    text-align: center;
  }
  .welcome h1 {
    margin: 0 0 4px;
    font-size: 34px;
    letter-spacing: 0.5px;
  }
  .welcome p {
    max-width: 460px;
    margin: 0;
    color: var(--muted);
  }
  .accent {
    color: var(--accent);
  }
  .primary {
    margin-top: 8px;
    padding: 9px 18px;
    border: 1px solid var(--accent);
    border-radius: 6px;
    background: transparent;
    color: var(--accent);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .primary:hover {
    background: var(--accent);
    color: var(--bg);
  }
  .hint {
    font-size: 12.5px;
  }

  .layout {
    display: grid;
    grid-template-columns: 260px 1fr;
    height: 100%;
  }
  .sidebar {
    display: flex;
    flex-direction: column;
    min-width: 0;
    border-right: 1px solid var(--border);
    background: var(--panel);
  }
  .sidebar header {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 10px 8px 6px 12px;
  }
  .vault-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    padding: 4px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--fg-strong);
    font: inherit;
    font-weight: 600;
    text-align: left;
    white-space: nowrap;
    text-overflow: ellipsis;
    cursor: pointer;
  }
  .vault-name:hover {
    background: var(--hover);
  }
  .actions {
    display: flex;
    gap: 2px;
  }
  .actions button {
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    font-size: 15px;
    cursor: pointer;
  }
  .actions button:hover {
    background: var(--hover);
    color: var(--accent);
  }
  .side-actions {
    display: flex;
    gap: 6px;
    margin: 2px 10px 10px;
  }
  .side-actions .new-box {
    flex: 1;
    margin: 0;
  }
  .progress-btn {
    width: 34px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .progress-btn:hover {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .new-box {
    margin: 2px 10px 10px;
    padding: 6px 10px;
    border: 1px dashed var(--accent-dim);
    border-radius: 6px;
    background: none;
    color: var(--accent);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  .new-box:hover {
    border-style: solid;
    background: var(--active);
  }
  .create {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0 10px 8px;
  }
  .create input {
    padding: 6px 8px;
    border: 1px solid var(--accent-dim);
    border-radius: 4px;
    outline: none;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 13.5px;
  }
  .create small {
    color: var(--muted);
    font-size: 11.5px;
  }
  .tree {
    flex: 1;
    overflow: auto;
    padding: 0 6px 12px;
  }
  .root {
    width: 100%;
    padding: 3px 8px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    text-align: left;
    cursor: pointer;
  }
  .root:hover {
    background: var(--hover);
  }
  .root.target {
    color: var(--accent);
  }

  .main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .crumbs {
    padding: 8px 16px;
    color: var(--muted);
    font-size: 12.5px;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .box-error {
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
    overflow: auto;
    border-left: 1px solid var(--border);
    background: var(--panel);
  }
  .editor-col {
    flex: 1;
    min-width: 0;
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
  kbd {
    padding: 1px 5px;
    border: 1px solid var(--border);
    border-radius: 3px;
    font-family: var(--font-mono);
    font-size: 12px;
  }
  .statusbar {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 26px;
    padding: 0 12px;
    border-top: 1px solid var(--border);
    background: var(--panel);
    font-size: 12px;
  }
  .spacer {
    flex: 1;
  }
  .statusbar .hint {
    color: var(--muted);
    font-size: 11.5px;
  }
  .flash {
    color: var(--accent);
  }
  .status {
    color: var(--muted);
  }
  .status.unsaved,
  .status.saving {
    color: var(--code);
  }
  .status.error,
  .error {
    color: var(--danger);
  }
  .statusbar .error {
    overflow: hidden;
    border: 0;
    background: none;
    font: inherit;
    white-space: nowrap;
    text-overflow: ellipsis;
    cursor: pointer;
  }
</style>
