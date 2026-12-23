// The open vault: its folder tree, the open note, saving, and moving between
// notes. Other state classes react to `note` and `boxName`, and hear about
// saves through `onSaved`.
import { SvelteSet } from 'svelte/reactivity';
import { api, errorMessage, type Entry, type VaultInfo } from '$lib/api';
import { flattenNotes } from '$lib/util/tree';
import { TECHNIQUES_DIR, TECHNIQUE_TEMPLATE, boxOf } from '$lib/core/paths';
import { startupMark } from '$lib/core/startup';
import type { Ui } from './ui.svelte';

const parentOf = (p: string) => (p.includes('/') ? p.slice(0, p.lastIndexOf('/')) : '');

/** The note open in the editor. */
export interface Note {
  path: string;
  text: string;
}
export type SaveStatus = 'saved' | 'unsaved' | 'saving' | 'error';

export class Workspace {
  vault = $state<VaultInfo | null>(null);
  tree = $state<Entry[]>([]);
  note = $state<Note | null>(null);
  /** Folder new notes and folders go into ("" = vault root). */
  targetDir = $state('');
  status = $state<SaveStatus>('saved');
  /** Until the last vault has been reopened (or found missing). */
  starting = $state(true);
  /** The editor, bound by App; used to flush pending edits first. */
  editor = $state<{ flush: () => Promise<void> }>();
  readonly expanded = new SvelteSet<string>();

  readonly notes = $derived(flattenNotes(this.tree));
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- a throwaway Set that only removes duplicates
  readonly linkNames = $derived([...new Set(this.notes.map((n) => n.name))].sort((a, b) => a.localeCompare(b)));
  /** The box the open note belongs to (it drives the box header). */
  readonly boxName = $derived(boxOf(this.note?.path));

  /** Called after every successful save of a note from the editor. */
  readonly onSaved: ((path: string) => void)[] = [];

  constructor(private ui: Ui) {}

  /** Save pending editor changes now. */
  flush(): Promise<void> {
    return this.editor?.flush() ?? Promise.resolve();
  }

  async refresh() {
    this.tree = await api.listTree();
  }

  /** Reopen the last vault on start-up. */
  async start() {
    try {
      startupMark('open-vault:sent');
      const info = await api.openLastVault();
      startupMark('open-vault:done');
      await this.use(info);
      startupMark('tree:loaded');
    } catch (e) {
      this.ui.fail(e);
    } finally {
      this.starting = false;
    }
  }

  async pickVault() {
    try {
      await this.flush();
      await this.use(await api.pickVault());
    } catch (e) {
      this.ui.fail(e);
    }
  }

  private async use(info: VaultInfo | null) {
    if (!info) return;
    this.vault = info;
    this.note = null;
    this.ui.view = 'note';
    this.targetDir = '';
    this.expanded.clear();
    await this.refresh();
    if (info.scaffolded) await this.openNote('Welcome.md');
  }

  async openNote(path: string) {
    try {
      this.ui.view = 'note';
      if (this.note?.path === path) return;
      await this.flush();
      const text = await api.readNote(path);
      this.note = { path, text };
      this.status = 'saved';
      this.targetDir = parentOf(path);
      for (let p = this.targetDir; p; p = parentOf(p)) this.expanded.add(p);
    } catch (e) {
      this.ui.fail(e);
    }
  }

  /**
   * Close the open note without saving (its file is gone, e.g. its box was
   * deleted). Call flush() first if edits might be pending.
   */
  closeNote() {
    this.note = null;
    this.status = 'saved';
    this.targetDir = '';
  }

  /** Re-read the open note if it's one of `paths` (a backend change touched it). */
  async reloadIfOpen(paths: string[]) {
    const open = this.note;
    if (open && paths.includes(open.path)) this.note = { path: open.path, text: await api.readNote(open.path) };
  }

  /**
   * Run a backend change that rewrites vault files. Pending editor edits are
   * saved first, and the open note is reloaded if the change touched it.
   */
  async mutate<T>(op: () => Promise<T>, touched: string[]): Promise<T> {
    await this.flush();
    const result = await op();
    await this.reloadIfOpen(touched);
    return result;
  }

  /** The editor's save hook. Errors are shown and re-thrown so the editor keeps the edit. */
  save = async (path: string, text: string) => {
    try {
      await api.writeNote(path, text);
      for (const listener of this.onSaved) listener(path);
    } catch (e) {
      this.ui.fail(e);
      throw e;
    }
  };

  /**
   * A folder row was clicked: it becomes the folder new notes go into. A box
   * opens (and expands); clicking the open, expanded box again collapses it.
   */
  async selectDir(path: string, isBox: boolean) {
    this.targetDir = path;
    if (isBox) {
      const isOpen = !!this.note?.path.startsWith(`${path}/`);
      if (isOpen && this.expanded.has(path)) {
        this.expanded.delete(path);
        return;
      }
      this.expanded.add(path);
      await this.openNote(`${path}/box.md`);
    } else if (this.expanded.has(path)) {
      this.expanded.delete(path);
    } else {
      this.expanded.add(path);
    }
  }

  async createEntry(kind: 'note' | 'folder', name: string) {
    try {
      const dir = this.targetDir;
      if (dir) this.expanded.add(dir);
      if (kind === 'note') {
        const path = await api.createNote(dir, name);
        await this.refresh();
        await this.openNote(path);
      } else {
        const path = await api.createFolder(dir, name);
        this.expanded.add(path);
        this.targetDir = path;
        await this.refresh();
      }
    } catch (e) {
      this.ui.fail(e);
    }
  }

  /**
   * Move a note or folder to the vault's .trash/ (after the user confirmed).
   * Resolves to an error message, or null on success.
   */
  async deleteEntry(path: string): Promise<string | null> {
    const inside = (p: string) => p === path || p.startsWith(`${path}/`);
    try {
      await this.flush();
      const movedTo = await api.deleteEntry(path);
      this.ui.close();
      if (this.note && inside(this.note.path)) this.closeNote();
      if (inside(this.targetDir)) this.targetDir = parentOf(path);
      for (const p of [...this.expanded]) if (inside(p)) this.expanded.delete(p);
      await this.refresh();
      this.ui.showFlash(`Deleted ${path.replace(/\.md$/i, '')} (moved to ${movedTo})`);
      return null;
    } catch (e) {
      return errorMessage(e);
    }
  }

  /** Follow [[target]]: open it, or create it as a technique note. */
  async followLink(target: string) {
    try {
      await this.flush();
      const found = await api.resolveLink(target);
      if (found) return void (await this.openNote(found));
      if (target.includes('/')) return void this.ui.showFlash(`No note at ${target}`);
      if (!this.tree.some((e) => e.kind === 'dir' && e.name === TECHNIQUES_DIR)) {
        await api.createFolder('', TECHNIQUES_DIR);
      }
      const path = await api.createNote(TECHNIQUES_DIR, target);
      // Body from templates/technique.md when it exists; otherwise create_note's "# Title".
      const template = await api.readNote(TECHNIQUE_TEMPLATE).catch(() => null);
      if (template) await api.writeNote(path, template.replaceAll('{{NAME}}', target.replace(/\.md$/i, '')));
      await this.refresh();
      await this.openNote(path);
      this.ui.showFlash(`Created ${path}`);
    } catch (e) {
      this.ui.fail(e);
    }
  }
}
