// Notes that link to the open note, for the side panel.
import { untrack } from 'svelte';
import { api, type Backlink } from '$lib/api';
import type { Workspace } from './workspace.svelte';

export class BacklinksState {
  links = $state<Backlink[]>([]);

  constructor(private ws: Workspace) {
    $effect(() => {
      void ws.note?.path;
      untrack(() => void this.load());
    });
  }

  async load() {
    const path = this.ws.note?.path;
    if (!path) {
      this.links = [];
      return;
    }
    try {
      const r = await api.backlinks(path);
      if (this.ws.note?.path === path) this.links = r;
    } catch {
      this.links = [];
    }
  }
}
