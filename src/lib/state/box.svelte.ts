// The box the open note belongs to: its details, phase and milestones, and
// the box-level actions (create, edit, delete, log, import).
import { untrack } from 'svelte';
import { api, errorMessage, type BoxPatch, type BoxView, type EvidenceResult, type ImportResult, type LogKind, type NewBox } from '$lib/api';
import { boxNotesPath } from '$lib/core/paths';
import type { Ui } from './ui.svelte';
import type { Workspace } from './workspace.svelte';

/** What the new-box and edit-box forms submit. */
export type BoxFormValues = NewBox & { retired: boolean };

export class BoxState {
  /** The open box, or null when the note isn't in a box (or box.md is broken). */
  box = $state<BoxView | null>(null);
  /** Why box.md couldn't be read, if it couldn't. */
  error = $state<string | null>(null);

  constructor(
    private ws: Workspace,
    private ui: Ui,
  ) {
    // Load the box whenever the open note moves into a different one.
    $effect(() => {
      const name = ws.boxName;
      untrack(() => void this.load(name));
    });
    // Hand edits to box.md frontmatter show up in the header, including
    // recovering from a previously broken box.md.
    ws.onSaved.push((path) => {
      const name = ws.boxName;
      if (name && path === boxNotesPath(name)) void this.load(name);
    });
  }

  async load(name: string | null) {
    if (!name) {
      [this.box, this.error] = [null, null];
      return;
    }
    try {
      const v = await api.getBox(name);
      if (this.ws.boxName === name) [this.box, this.error] = [v, null];
    } catch (e) {
      if (this.ws.boxName === name) [this.box, this.error] = [null, errorMessage(e)];
    }
  }

  /** Change box details; resolves to an error message, or null on success. */
  async update(patch: BoxPatch): Promise<string | null> {
    if (!this.box) return 'no box open';
    const b = this.box;
    try {
      this.box = await this.ws.mutate(() => api.updateBox(b.meta.name, patch), [b.notes, b.timeline]);
      this.error = null;
      return null;
    } catch (e) {
      return errorMessage(e);
    }
  }

  /** Phase and milestone clicks in the header, with a confirmation message. */
  async updateFromHeader(patch: BoxPatch) {
    const err = await this.update(patch);
    if (err) this.ui.error = err;
    else if (patch.phase === 'retro' && this.box?.retro) {
      await this.ws.openNote(this.box.retro);
      this.ui.showFlash('Retrospective ready: your numbers are filled in');
    } else if (patch.phase) this.ui.showFlash(`Phase → ${patch.phase}`);
    else if (patch.userOwned || patch.rootOwned) this.ui.showFlash(`${patch.userOwned ? 'User' : 'Root'} owned ◆`);
  }

  /** A box's properties icon in the tree: open the box, then its Edit dialog. */
  async openEdit(boxDir: string) {
    const name = boxDir.slice(boxDir.lastIndexOf('/') + 1);
    await this.ws.openNote(`${boxDir}/box.md`);
    await this.load(name);
    if (this.box?.meta.name === name) this.ui.open('edit-box');
    else this.ui.error = this.error ?? `Can't open ${name}`;
  }

  /** The Edit dialog. */
  async saveForm(v: BoxFormValues): Promise<string | null> {
    const err = await this.update({
      ip: v.ip,
      domain: v.domain,
      hosts: v.hosts,
      os: v.os,
      difficulty: v.difficulty,
      profile: v.profile,
      retired: v.retired,
      vars: v.vars,
    });
    if (!err) this.ui.close();
    return err;
  }

  /** The New box dialog; opens the new box's notes. */
  async create(v: BoxFormValues): Promise<string | null> {
    try {
      await this.ws.flush();
      const created = await api.createBox(v);
      this.ui.close();
      await this.ws.refresh();
      await this.ws.openNote(created.notes);
      this.ui.showFlash(`Box ${created.meta.name} created`);
      return null;
    } catch (e) {
      return errorMessage(e);
    }
  }

  /**
   * The Delete box dialog, after the user confirmed: the box's folder moves to
   * the vault's .trash/. Resolves to an error message, or null on success.
   */
  async delete(): Promise<string | null> {
    if (!this.box) return 'no box open';
    const name = this.box.meta.name;
    try {
      await this.ws.flush();
      const movedTo = await api.deleteBox(name);
      this.ui.close();
      this.ws.closeNote();
      await this.ws.refresh();
      this.ui.showFlash(`Box ${name} deleted (moved to ${movedTo})`);
      return null;
    } catch (e) {
      return errorMessage(e);
    }
  }

  /** The quick log (Ctrl+L). */
  async log(kind: LogKind, text: string): Promise<boolean> {
    if (!this.box) return false;
    const b = this.box;
    try {
      await this.ws.mutate(() => api.appendTimeline(b.meta.name, kind, text), [b.timeline]);
      this.ui.close();
      this.ui.showFlash('Logged to timeline');
      return true;
    } catch (e) {
      this.ui.fail(e);
      return false;
    }
  }

  /** After a scan import: new service notes, a timeline entry, maybe a new IP. */
  /** Add a service by hand and open its note; resolves to an error message, or null. */
  async addService(port: number, proto: string, service: string): Promise<string | null> {
    const b = this.box;
    if (!b) return 'Open a box first';
    try {
      const s = await this.ws.mutate(() => api.addService(b.meta.name, port, proto, service), [b.timeline]);
      this.ui.close();
      await this.ws.refresh();
      await this.load(b.meta.name);
      await this.ws.openNote(s.path);
      this.ui.showFlash(`Added ${s.port}/${s.proto} ${s.service}`);
      return null;
    } catch (e) {
      return errorMessage(e);
    }
  }

  async imported(r: ImportResult) {
    this.ui.close();
    if (!this.box) return;
    const b = this.box;
    await this.ws.refresh();
    await this.load(b.meta.name);
    await this.ws.reloadIfOpen([b.timeline, b.notes]);
    const n = r.created + r.updated;
    this.ui.showFlash(`Imported: ${r.created} new, ${r.updated} updated service${n === 1 ? '' : 's'}`);
  }

  /** Other tool output was stored as evidence (docs/features.md#tool-output-as-evidence). */
  async addedEvidence(r: EvidenceResult) {
    this.ui.close();
    if (!this.box) return;
    const b = this.box;
    await this.ws.refresh();
    await this.load(b.meta.name);
    await this.ws.reloadIfOpen([b.timeline, b.notes, r.target]);
    const extra = [r.domainSet ? 'domain set' : '', r.hostsAdded ? `${r.hostsAdded} host${r.hostsAdded === 1 ? '' : 's'} added` : '']
      .filter(Boolean)
      .join(', ');
    this.ui.showFlash(`Evidence added${extra ? ` (${extra})` : ''}`);
  }
}
