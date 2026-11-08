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
  import { createState, createView, type EditorHooks } from './editor/setup';

  interface Props {
    note: Note;
    save: (path: string, text: string) => Promise<void>;
    onstatus: (s: SaveStatus) => void;
  }

  let { note, save, onstatus }: Props = $props();

  const AUTOSAVE_MS = 600;

  let host: HTMLDivElement;
  let view: EditorView | undefined;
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
    loaded = n;
    dirty = false;
    view.setState(createState(n.text, hooks)); // fresh state: undo history is per note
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

<div class="editor" bind:this={host}></div>

<style>
  .editor {
    height: 100%;
    overflow: hidden;
  }
</style>
