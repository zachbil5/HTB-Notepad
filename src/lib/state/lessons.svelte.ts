// Retrospective lessons in the side panel (docs/features.md#lessons-into-playbooks): the lines under
// "Playbook changes" in the open box's retro.md, and promoting one into a
// playbook as a new step or a hint. Loaded only while retro.md is open.
import { untrack } from 'svelte';
import { api, type Lessons } from '$lib/api';
import type { BoxState } from './box.svelte';
import type { GuideState } from './guide.svelte';
import type { Ui } from './ui.svelte';
import type { Workspace } from './workspace.svelte';

export class LessonsState {
  lessons = $state<Lessons | null>(null);

  constructor(
    private ws: Workspace,
    private ui: Ui,
    private boxes: BoxState,
    private guide: GuideState,
  ) {
    $effect(() => {
      void [ws.note?.path, boxes.box];
      untrack(() => void this.load());
    });
    // The retro edited (a lesson added or changed), or a playbook edited.
    ws.onSaved.push((path) => {
      if (this.isOpen && (path === this.boxes.box?.retro || path.startsWith('playbooks/'))) void this.load();
    });
  }

  /** Whether the open note is the open box's retrospective. */
  get isOpen() {
    const retro = this.boxes.box?.retro;
    return !!retro && this.ws.note?.path === retro;
  }

  async load() {
    const name = this.boxes.box?.meta.name;
    if (!name || !this.isOpen) {
      this.lessons = null;
      return;
    }
    try {
      const l = await api.retroLessons(name);
      if (this.boxes.box?.meta.name === name && this.isOpen) this.lessons = l;
    } catch (e) {
      this.lessons = null;
      this.ui.fail(e);
    }
  }

  /** Add a lesson to a playbook: a hint on `step`, or a new last step. */
  async promote(text: string, playbook: string, step: string | null): Promise<boolean> {
    const name = this.boxes.box?.meta.name;
    const target = this.lessons?.playbooks.find((p) => p.id === playbook);
    if (!name || !target) return false;
    try {
      const title = await this.ws.mutate(() => api.promoteLesson(name, text, playbook, step), []);
      await this.ws.refresh();
      await Promise.all([this.load(), this.guide.load()]);
      this.ui.showFlash(step ? `Added as a hint in ${title}` : `Added as a new step in ${title}`);
      return true;
    } catch (e) {
      this.ui.fail(e);
      return false;
    }
  }
}
