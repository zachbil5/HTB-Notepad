// The Drill row's badge in the sidebar (docs/features.md#recall-drills): reviewed cards due
// today or earlier. Refreshed when a vault opens and whenever the main view
// changes (so it updates after a session). Not here: the Drill view itself.
import { untrack } from 'svelte';
import { api } from '$lib/api';
import type { Ui } from './ui.svelte';
import type { Workspace } from './workspace.svelte';

export class DrillState {
  due = $state(0);

  constructor(
    private ws: Workspace,
    ui: Ui,
  ) {
    $effect(() => {
      void [ws.vault, ui.view];
      untrack(() => void this.load());
    });
  }

  async load() {
    if (!this.ws.vault) {
      this.due = 0;
      return;
    }
    try {
      this.due = (await api.drillOverview()).due;
    } catch {
      this.due = 0; // a badge isn't worth an error message
    }
  }
}
