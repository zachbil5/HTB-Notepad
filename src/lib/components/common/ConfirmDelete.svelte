<script lang="ts">
  // "Are you sure?" before deleting a box, note or folder. It only asks and
  // reports; the caller does the delete (everything moves to the vault's .trash/).
  import type { DeleteKind } from '$lib/state/ui.svelte';

  interface Props {
    name: string;
    kind: DeleteKind;
    /** Resolves to an error message, or null when the box was deleted. */
    onconfirm: () => Promise<string | null>;
    oncancel: () => void;
  }

  let { name, kind, onconfirm, oncancel }: Props = $props();

  const DETAIL: Record<DeleteKind, string> = {
    box: "Its notes, timeline, loot, service notes and scans move to the vault's .trash folder.",
    folder: "The folder and everything in it move to the vault's .trash folder.",
    note: "The note moves to the vault's .trash folder.",
  };
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function confirm() {
    busy = true;
    error = await onconfirm();
    busy = false;
  }
</script>

<div class="body">
  <p class="ask">Are you sure you want to delete <strong>{name}</strong>?</p>
  <p class="muted">{DETAIL[kind]} You can get it back from there by hand; the app won't show it again.</p>
  {#if error}<p class="error">{error}</p>{/if}
  <div class="dialog-footer">
    <!-- Cancel has focus, so Enter or Esc never deletes by accident. -->
    <!-- svelte-ignore a11y_autofocus -->
    <button type="button" class="ghost" autofocus disabled={busy} onclick={oncancel}>Cancel</button>
    <button type="button" class="danger" disabled={busy} onclick={confirm}>
      {busy ? 'Deleting…' : `Delete ${name}`}
    </button>
  </div>
</div>

<style>
  .body {
    padding: 4px 18px 16px;
  }
  .ask {
    margin: 6px 0 8px;
    color: var(--fg-strong);
    font-size: 15px;
  }
  .muted {
    margin: 0;
    font-size: 13px;
    line-height: 1.5;
  }
</style>
