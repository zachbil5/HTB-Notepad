// The playbook guide in the side panel: which playbooks apply to the open
// note, step progress, saved commands and reference links.
import { untrack } from 'svelte';
import { api, type Guide, type PlaybookView, type StepState, type StepView } from '$lib/api';
import { WELCOME_NOTE } from '$lib/core/paths';
import type { BoxState } from './box.svelte';
import type { Ui } from './ui.svelte';
import type { Workspace } from './workspace.svelte';

export class GuideState {
  guide = $state<Guide | null>(null);

  constructor(
    private ws: Workspace,
    private ui: Ui,
    boxes: BoxState,
  ) {
    // Reload when the open note changes, or the box changes (phase, OS and
    // variables decide which playbooks apply and how commands render).
    $effect(() => {
      void [ws.boxName, ws.note?.path, boxes.box];
      untrack(() => void this.load());
    });
    // A playbook, profile or this note's step progress edited by hand.
    ws.onSaved.push((path) => {
      const g = this.guide;
      if (g && (path.startsWith('playbooks/') || path.startsWith('profiles/') || path === g.stateNote)) {
        void this.load();
      }
    });
  }

  async load() {
    const name = this.ws.boxName;
    const path = this.ws.note?.path;
    if (!name || !path) {
      this.guide = null;
      return;
    }
    try {
      const g = await api.getGuide(name, path);
      if (this.ws.boxName === name && this.ws.note?.path === path) this.guide = g;
    } catch {
      this.guide = null; // box.md errors are already shown by the header
    }
  }

  async setStepState(step: StepView, state: StepState) {
    const g = this.guide;
    if (!g) return;
    try {
      await this.ws.mutate(() => api.setStepState(g.stateNote, step.key, state), [g.stateNote]);
      await this.load();
    } catch (e) {
      this.ui.fail(e);
    }
  }

  /** Reveal the next rung of a step's hint ladder (counted, docs/features.md#hint-ladder). */
  async revealHint(step: StepView) {
    const g = this.guide;
    if (!g || step.hintsRevealed >= step.hintRungs) return;
    try {
      await this.ws.mutate(() => api.revealHint(g.stateNote, step.key, step.hintsRevealed + 1), [g.stateNote]);
      await this.load();
    } catch (e) {
      this.ui.fail(e);
    }
  }

  async saveCommand(p: PlaybookView, step: StepView, cmd: string): Promise<boolean> {
    try {
      await this.ws.mutate(() => api.setStepCommand(p.id, step.id, cmd), [p.path]);
      await this.load();
      this.ui.showFlash(cmd.trim() ? 'Command saved to playbook' : 'Command removed');
      return true;
    } catch (e) {
      this.ui.fail(e);
      return false;
    }
  }

  async openReference(id: string) {
    try {
      await api.openReference(id, this.ws.boxName);
    } catch (e) {
      this.ui.fail(e);
    }
  }

  /** Add the starter hints to existing playbook steps that have none. */
  async addStarterHints() {
    try {
      const n = await api.addStarterHints();
      await this.ws.refresh();
      await this.load();
      this.ui.showFlash(n ? `Added hints to ${n} step${n === 1 ? '' : 's'}` : 'Every matching step already has hints');
    } catch (e) {
      this.ui.fail(e);
    }
  }

  /** Replace Welcome.md with the latest version; the old one goes to .trash. */
  async refreshWelcome() {
    try {
      const changed = await this.ws.mutate(() => api.refreshWelcome(), [WELCOME_NOTE]);
      await this.ws.refresh();
      this.ui.showFlash(changed ? 'Welcome page updated (the old one is in .trash)' : 'The Welcome page is already the latest');
    } catch (e) {
      this.ui.fail(e);
    }
  }

  /** Add the starter playbooks, profiles and templates that are missing. */
  async seed() {
    try {
      const n = await api.seedPlaybooks();
      await this.ws.refresh();
      await this.load();
      this.ui.showFlash(`Added ${n} starter file${n === 1 ? '' : 's'} (playbooks, profiles, templates)`);
    } catch (e) {
      this.ui.fail(e);
    }
  }
}
