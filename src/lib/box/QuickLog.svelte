<script lang="ts">
  import { onMount } from 'svelte';
  import type { LogKind, Phase } from '../api';

  interface Props {
    phase: Phase;
    /** Optional starting entry, e.g. from a playbook step marked "found". */
    initial?: { kind: LogKind; text: string };
    /** Resolves true when the entry was written. */
    onsubmit: (kind: LogKind, text: string) => Promise<boolean>;
    oncancel: () => void;
  }

  let { phase, initial, onsubmit, oncancel }: Props = $props();
  const start = (() => initial ?? { kind: 'note' as LogKind, text: '' })();

  const kinds: { id: LogKind; label: string; hint: string }[] = [
    { id: 'note', label: 'Note', hint: 'Anything worth remembering' },
    { id: 'finding', label: 'Finding', hint: 'Something that moves you forward' },
    { id: 'dead-end', label: 'Dead end', hint: "Tried it, didn't work, and why" },
    { id: 'command', label: 'Command', hint: 'A command you ran (stored as a bash block)' },
    { id: 'output', label: 'Output', hint: 'Pasted tool output (stored as a code block, escape codes stripped)' },
  ];

  let kind = $state<LogKind>(start.kind);
  let text = $state(start.text);
  let busy = $state(false);
  let textarea: HTMLTextAreaElement;

  const mono = $derived(kind === 'command' || kind === 'output');
  const hint = $derived(kinds.find((k) => k.id === kind)?.hint ?? '');

  onMount(() => textarea.focus());

  function onpaste(e: ClipboardEvent) {
    // A multi-line paste into an empty note is almost always tool output.
    const pasted = e.clipboardData?.getData('text') ?? '';
    if (kind === 'note' && !text.trim() && pasted.split('\n').length > 3) kind = 'output';
  }

  async function submit() {
    if (busy || !text.trim()) return;
    busy = true;
    await onsubmit(kind, text);
    busy = false;
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      void submit();
    } else if (e.altKey && /^[1-5]$/.test(e.key)) {
      e.preventDefault();
      kind = kinds[Number(e.key) - 1].id;
    }
  }
</script>

<div class="log">
  <div class="kinds" role="radiogroup" aria-label="Entry type">
    {#each kinds as k, i (k.id)}
      <button
        type="button"
        role="radio"
        aria-checked={kind === k.id}
        class:active={kind === k.id}
        title="{k.hint} (Alt+{i + 1})"
        onclick={() => {
          kind = k.id;
          textarea.focus();
        }}>{k.label}</button
      >
    {/each}
  </div>
  <textarea
    bind:this={textarea}
    bind:value={text}
    class:mono
    rows="8"
    spellcheck={!mono}
    placeholder={hint}
    {onkeydown}
    {onpaste}
  ></textarea>
  <footer>
    <span class="meta">Phase: <b>{phase}</b> · <kbd>Ctrl</kbd>+<kbd>Enter</kbd> to save · <kbd>Esc</kbd> to cancel</span>
    <button type="button" class="ghost" onclick={oncancel}>Cancel</button>
    <button type="button" class="primary" disabled={busy || !text.trim()} onclick={submit}>Log it</button>
  </footer>
</div>

<style>
  .log {
    padding: 6px 20px 16px;
  }
  .kinds {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 10px;
  }
  .kinds button {
    padding: 4px 10px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  .kinds button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  textarea {
    width: 100%;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    outline: none;
    resize: vertical;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 14px;
    line-height: 1.5;
  }
  textarea:focus {
    border-color: var(--accent-dim);
  }
  textarea.mono {
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
  }
  .meta {
    flex: 1;
    color: var(--muted);
    font-size: 12px;
  }
  kbd {
    padding: 0 4px;
    border: 1px solid var(--border);
    border-radius: 3px;
    font-family: var(--font-mono);
    font-size: 11px;
  }
  .ghost {
    padding: 7px 14px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--muted);
    font: inherit;
    cursor: pointer;
  }
  .ghost:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .primary {
    padding: 7px 16px;
    border: 1px solid var(--accent);
    border-radius: 5px;
    background: var(--accent);
    color: var(--bg);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .primary:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
