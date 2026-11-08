// [[Wikilink]] behaviour in the editor: Ctrl/Cmd+click or Ctrl/Cmd+Enter to
// follow, and note-name completion after typing "[[".
import { autocompletion, type CompletionContext, type CompletionResult } from '@codemirror/autocomplete';
import type { EditorState, Extension } from '@codemirror/state';
import { EditorView, keymap } from '@codemirror/view';

export interface LinkHooks {
  onLink: (target: string) => void;
  linkTargets: () => string[];
}

/** The wikilink target under `pos`, if any (`[[Name|alias]]` → "Name"). */
export function linkAt(state: EditorState, pos: number): string | null {
  const line = state.doc.lineAt(pos);
  const re = /\[\[([^[\]\n]+)\]\]/g;
  for (let m = re.exec(line.text); m; m = re.exec(line.text)) {
    const from = line.from + m.index;
    const to = from + m[0].length;
    if (pos >= from && pos <= to) {
      const target = m[1].split('|')[0].split('#')[0].trim();
      return target || null;
    }
  }
  return null;
}

function completion(hooks: LinkHooks) {
  return (ctx: CompletionContext): CompletionResult | null => {
    const m = ctx.matchBefore(/\[\[[^[\]\n|#]*$/);
    if (!m) return null;
    const closed = ctx.state.sliceDoc(ctx.pos, ctx.pos + 2) === ']]';
    return {
      from: m.from + 2,
      options: hooks.linkTargets().map((name) => ({ label: name, apply: closed ? name : `${name}]]` })),
      validFor: /^[^[\]\n|#]*$/,
    };
  };
}

export function wikilinkBehaviour(hooks: LinkHooks): Extension[] {
  return [
    autocompletion({ override: [completion(hooks)], icons: false, activateOnTyping: true }),
    EditorView.domEventHandlers({
      mousedown(e, view) {
        if (!(e.ctrlKey || e.metaKey) || e.button !== 0) return false;
        const pos = view.posAtCoords({ x: e.clientX, y: e.clientY });
        const target = pos == null ? null : linkAt(view.state, pos);
        if (!target) return false;
        e.preventDefault();
        hooks.onLink(target);
        return true;
      },
    }),
    keymap.of([
      {
        key: 'Mod-Enter',
        run: (view) => {
          const target = linkAt(view.state, view.state.selection.main.head);
          if (target) hooks.onLink(target);
          return !!target;
        },
      },
    ]),
  ];
}
