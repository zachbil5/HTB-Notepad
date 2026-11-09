<script lang="ts">
  import type { SaveStatus } from '$lib/state/workspace.svelte';

  interface Props {
    error?: string | null;
    flash?: string | null;
    ondismiss?: () => void;
    /** Shortcut hints on the right. */
    hints?: string[];
    /** Save state of the open note, if any. */
    status?: SaveStatus | null;
  }

  let { error = null, flash = null, ondismiss, hints = [], status = null }: Props = $props();

  const statusLabel: Record<SaveStatus, string> = {
    saved: 'Saved',
    unsaved: 'Unsaved',
    saving: 'Saving…',
    error: 'Save failed',
  };
</script>

<footer class="statusbar">
  {#if error}
    <button class="error" title="Dismiss" onclick={ondismiss}>⚠ {error}</button>
  {:else if flash}
    <span class="flash">{flash}</span>
  {/if}
  <span class="spacer"></span>
  {#each hints as h (h)}<span class="hint">{h}</span>{/each}
  {#if status}<span class="status {status}">{statusLabel[status]}</span>{/if}
</footer>

<style>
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
  .hint {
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
  .error {
    overflow: hidden;
    border: 0;
    background: none;
    font: inherit;
    white-space: nowrap;
    text-overflow: ellipsis;
    cursor: pointer;
  }
</style>
