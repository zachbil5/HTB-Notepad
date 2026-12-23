// The open box's loot, shown masked by default (docs/features.md#loot). Raw mode shows
// loot.md in the editor with the secrets in plain text.
import { untrack } from 'svelte';
import { api, type Loot } from '$lib/api';
import type { BoxState } from './box.svelte';
import type { Ui } from './ui.svelte';
import type { Workspace } from './workspace.svelte';

export class LootState {
  loot = $state<Loot | null>(null);
  /** Show loot.md in the editor (unmasked) instead of the masked view. */
  raw = $state(false);
  constructor(
    private ws: Workspace,
    private ui: Ui,
    private boxes: BoxState,
  ) {
    $effect(() => {
      void [this.isOpen, boxes.box?.meta.name];
      untrack(() => {
        if (!this.isOpen) this.raw = false; // always reopen loot masked
        void this.load();
      });
    });
  }

  /** The open note is this box's loot.md. (A getter over reactive state, so it's reactive too.) */
  get isOpen(): boolean {
    return !!this.boxes.box && this.ws.note?.path === this.boxes.box.loot;
  }

  async load() {
    const b = this.boxes.box;
    if (!b || !this.isOpen) {
      this.loot = null;
      return;
    }
    const name = b.meta.name;
    try {
      const v = await api.getLoot(name);
      if (this.boxes.box?.meta.name === name) this.loot = v.loot;
    } catch (e) {
      this.ui.fail(e);
    }
  }

  /** Save; a new user or root flag also ticks that milestone. */
  async save(next: Loot): Promise<boolean> {
    const b = this.boxes.box;
    if (!b) return false;
    try {
      const v = await this.ws.mutate(() => api.saveLoot(b.meta.name, next), [b.loot]);
      this.loot = v.loot;
      if (v.owned.length) {
        await this.boxes.load(b.meta.name);
        this.ui.showFlash(`${v.owned.map((o) => (o === 'user' ? 'User' : 'Root')).join(' + ')} owned ◆`);
      } else {
        this.ui.showFlash('Loot saved');
      }
      return true;
    } catch (e) {
      this.ui.fail(e);
      return false;
    }
  }
}
