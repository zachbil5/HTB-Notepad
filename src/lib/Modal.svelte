<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    onclose: () => void;
    children: Snippet;
    width?: number;
  }

  let { title, onclose, children, width = 520 }: Props = $props();
  let dialog: HTMLDialogElement;

  $effect(() => {
    dialog.showModal();
    // showModal() focuses the first focusable element (the close button);
    // move focus to the content's first field so you can type straight away.
    dialog.querySelector<HTMLElement>('[autofocus], input:not([type="hidden"]), textarea, select')?.focus();
    return () => dialog.close();
  });
</script>

<!-- Native <dialog>: focus trap, Esc (cancel event) and backdrop for free. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
  bind:this={dialog}
  style:width="min({width}px, calc(100vw - 32px))"
  aria-label={title}
  oncancel={(e) => {
    e.preventDefault();
    onclose();
  }}
  onclick={(e) => e.target === dialog && onclose()}
>
  <header>
    <h2>{title}</h2>
    <button type="button" class="close" aria-label="Close" onclick={onclose}>✕</button>
  </header>
  {@render children()}
</dialog>

<style>
  dialog {
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--panel);
    color: var(--fg);
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.55);
  }
  dialog::backdrop {
    background: rgba(3, 6, 10, 0.6);
  }
  header {
    display: flex;
    align-items: center;
    padding: 14px 16px 6px 20px;
  }
  h2 {
    flex: 1;
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }
  .close {
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .close:hover {
    background: var(--hover);
    color: var(--fg);
  }
</style>
