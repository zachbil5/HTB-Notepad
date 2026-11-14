<script lang="ts">
  // "Are you sure?" before deleting a box. It only asks and reports; the
  // delete itself is BoxState.delete (the folder moves to the vault's .trash/).
  interface Props {
    name: string;
    /** Resolves to an error message, or null when the box was deleted. */
    onconfirm: () => Promise<string | null>;
    oncancel: () => void;
  }

  let { name, onconfirm, oncancel }: Props = $props();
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
  <p class="muted">
    Its notes, timeline, loot, service notes and scans move to the vault's <code>.trash</code> folder. You can get
    them back from there by hand; the app won't show them again.
  </p>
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
