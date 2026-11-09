<script lang="ts" module>
  export type SaveStatus = 'saved' | 'unsaved' | 'saving' | 'error';
  export interface Note {
    path: string;
    text: string;
  }
</script>

<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import type { EditorView } from '@codemirror/view';
  import { Transaction } from '@codemirror/state';
  import { createState, createView, external, isHuge, type EditorHooks } from './editor/setup';
  import { AUTOSAVE_MS } from './timings';

  interface Props {
    note: Note;
    save: (path: string, text: string) => Promise<void>;
    onstatus: (s: SaveStatus) => void;
    /** Follow a [[wikilink]] (Ctrl/Cmd+click or Ctrl/Cmd+Enter). */
    onlink: (target: string) => void;
    /** Note names offered after typing [[. */
    linkTargets: () => string[];
  }

  let { note, save, onstatus, onlink, linkTargets }: Props = $props();


  let host: HTMLDivElement;
  let view: EditorView | undefined;
  /** Large note opened without markdown parsing or live preview. */
  let plain = $state(false);
  let loaded: Note | undefined;
  let dirty = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  // Saves are serialized so an older write can never land after a newer one.
  let chain: Promise<void> = Promise.resolve();

  const hooks: EditorHooks = {
    onChange: () => {
      dirty = true;
      onstatus('unsaved');
      clearTimeout(timer);
      timer = setTimeout(() => void flush(), AUTOSAVE_MS);
    },
    onSave: () => void flush(),
    onLink: (target) => onlink(target),
    linkTargets: () => linkTargets(),
  };

  /** Write any pending changes now. Safe to call at any time. */
  export function flush(): Promise<void> {
    clearTimeout(timer);
    if (!dirty || !view || !loaded) return chain;
    const path = loaded.path;
    const text = view.state.doc.toString();
    dirty = false;
    onstatus('saving');
    chain = chain.then(
      () =>
        save(path, text).then(
          () => {
            if (!dirty) onstatus('saved');
          },
          () => {
            onstatus('error');
            if (loaded?.path === path) dirty = true; // retry on next edit / flush
          },
        ),
    );
    return chain;
  }

  function load(n: Note) {
    if (!view || n === loaded) return;
    const samePath = loaded?.path === n.path;
    loaded = n;
    dirty = false;
    if (samePath) {
      // Same note changed on disk (e.g. a timeline append): swap the text in
      // place, keep the cursor, and don't treat it as an edit to save.
      const doc = view.state.doc;
      if (doc.toString() !== n.text) {
        const sel = view.state.selection.main;
        const len = n.text.length;
        view.dispatch({
          changes: { from: 0, to: doc.length, insert: n.text },
          selection: { anchor: Math.min(sel.anchor, len), head: Math.min(sel.head, len) },
          annotations: [external.of(true), Transaction.addToHistory.of(false)],
        });
      }
      return;
    }
    plain = isHuge(n.text);
    view.setState(createState(n.text, hooks, plain)); // fresh state: undo history is per note
    view.focus();
  }

  onMount(() => {
    view = createView(host, '', hooks);
    load(note);
    return () => {
      void flush();
      view?.destroy();
    };
  });

  $effect(() => {
    const n = note;
    untrack(() => load(n));
  });
</script>

{#if plain}
  <div class="plain-banner" role="note">
    Large note: opened as plain text (no live preview) so typing stays fast. Splitting long pasted output with blank
    lines or a code fence brings formatting back on next open.
  </div>
{/if}
<div class="editor" class:with-banner={plain} bind:this={host}></div>

<style>
  .editor {
    height: 100%;
    overflow: hidden;
  }
  .editor.with-banner {
    height: calc(100% - 34px);
  }
  .plain-banner {
    height: 34px;
    overflow: hidden;
    padding: 8px 16px;
    border-bottom: 1px solid var(--border);
    background: var(--panel);
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
