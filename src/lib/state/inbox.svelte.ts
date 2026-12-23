// The VM shared-folder inbox (docs/security.md#shared-folder-inbox): how many importable scans are
// waiting. Polled lightly, and only once an inbox folder has been set.
import { api } from '$lib/api';
import { INBOX_POLL_MS } from '$lib/core/timings';
import type { Workspace } from './workspace.svelte';

export class InboxState {
  /** Importable files waiting (rejected ones aren't counted). */
  count = $state(0);
  /** An inbox folder is configured. */
  isSet = $state(false);

  constructor(ws: Workspace) {
    // Check once when a vault opens.
    $effect(() => {
      if (ws.vault) void this.poll();
    });
    // Then a directory listing every few seconds while the window is visible.
    $effect(() => {
      const timer = setInterval(() => {
        if (ws.vault && this.isSet && document.visibilityState === 'visible') void this.poll();
      }, INBOX_POLL_MS);
      return () => clearInterval(timer);
    });
  }

  async poll() {
    try {
      const s = await api.listInbox();
      this.isSet = s.path !== null;
      this.count = s.files.filter((f) => !f.rejected).length;
    } catch {
      this.count = 0;
    }
  }
}
