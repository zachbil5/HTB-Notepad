import { Annotation, EditorState, type Extension } from '@codemirror/state';
import {
  EditorView,
  drawSelection,
  dropCursor,
  highlightSpecialChars,
  keymap,
  rectangularSelection,
} from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { HighlightStyle, bracketMatching, indentOnInput, syntaxHighlighting } from '@codemirror/language';
import { markdown, markdownLanguage } from '@codemirror/lang-markdown';
import { languages } from '@codemirror/language-data';
import { highlightSelectionMatches, searchKeymap } from '@codemirror/search';
import { tags as t } from '@lezer/highlight';
import { livePreview, wikilinks } from './livePreview';
import { wikilinkBehaviour, type LinkHooks } from './links';

const highlight = HighlightStyle.define([
  { tag: t.heading, fontWeight: '700', color: 'var(--heading)' },
  { tag: t.strong, fontWeight: '700', color: 'var(--fg-strong)' },
  { tag: t.emphasis, fontStyle: 'italic' },
  { tag: t.strikethrough, textDecoration: 'line-through', color: 'var(--muted)' },
  { tag: t.link, color: 'var(--link)' },
  { tag: t.url, color: 'var(--muted)' },
  { tag: t.monospace, fontFamily: 'var(--font-mono)', color: 'var(--code)', fontSize: '0.92em' },
  { tag: [t.processingInstruction, t.meta, t.contentSeparator], color: 'var(--muted)' },
  { tag: t.quote, color: 'var(--muted)' },
  // Fenced-code languages (bash, python, powershell, ...)
  { tag: [t.keyword, t.operatorKeyword, t.controlKeyword], color: '#ff7ab2' },
  { tag: [t.string, t.special(t.string)], color: '#a5e075' },
  { tag: [t.number, t.bool, t.null], color: '#ffb86c' },
  { tag: t.comment, color: '#6b7a8c', fontStyle: 'italic' },
  { tag: [t.function(t.variableName), t.function(t.propertyName)], color: '#6cb6ff' },
  { tag: [t.variableName, t.special(t.variableName)], color: '#e6edf3' },
  { tag: [t.typeName, t.className], color: '#7ee6e6' },
]);

const theme = EditorView.theme(
  {
    '&': { height: '100%', backgroundColor: 'var(--bg)', color: 'var(--fg)', fontSize: '16px' },
    '&.cm-focused': { outline: 'none' },
    '.cm-scroller': { fontFamily: 'var(--font-ui)', lineHeight: '1.7', padding: '28px 0 40vh' },
    '.cm-content': { maxWidth: '820px', margin: '0 auto', padding: '0 40px', caretColor: 'var(--accent)' },
    '.cm-line': { padding: '0 4px' },
    '.cm-cursor, .cm-dropCursor': { borderLeft: '2px solid var(--accent)' },
    '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection':
      { backgroundColor: 'var(--selection)' },
    '.cm-lp-h': { lineHeight: '1.35' },
    '.cm-lp-h1': { fontSize: '1.9em', paddingTop: '0.4em' },
    '.cm-lp-h2': { fontSize: '1.5em', paddingTop: '0.35em' },
    '.cm-lp-h3': { fontSize: '1.25em', paddingTop: '0.3em' },
    '.cm-lp-h4': { fontSize: '1.1em' },
    '.cm-lp-h5, .cm-lp-h6': { fontSize: '1em', color: 'var(--muted)' },
    '.cm-lp-code': {
      fontFamily: 'var(--font-mono)',
      fontSize: '0.9em',
      backgroundColor: 'var(--code-bg)',
      padding: '0 14px',
    },
    '.cm-lp-code-start': { borderRadius: '6px 6px 0 0', paddingTop: '4px' },
    '.cm-lp-code-end': { borderRadius: '0 0 6px 6px', paddingBottom: '4px' },
    '.cm-lp-quote': { borderLeft: '3px solid var(--accent-dim)', paddingLeft: '14px', color: 'var(--muted)' },
    '.cm-lp-hr': { borderBottom: '1px solid var(--border)', lineHeight: '0.9' },
    '.cm-lp-link': { color: 'var(--link)', textDecoration: 'underline', textUnderlineOffset: '3px' },
    // Descendant selectors so inner syntax-highlight spans don't override the colour.
    '.cm-lp-wikilink, .cm-lp-wikilink *': { color: 'var(--accent)' },
    // Frontmatter (properties): small, muted, monospace; overrides markdown styling inside it.
    '.cm-lp-fm, .cm-lp-fm *': {
      fontFamily: 'var(--font-mono)',
      fontSize: '12.5px',
      fontWeight: '400',
      fontStyle: 'normal',
      color: 'var(--muted)',
      textDecoration: 'none',
    },
    '.cm-lp-fm': { backgroundColor: 'var(--code-bg)', padding: '0 14px', lineHeight: '1.6' },
    '.cm-lp-fm-start': { borderRadius: '6px 6px 0 0', paddingTop: '4px' },
    '.cm-lp-fm-end': { borderRadius: '0 0 6px 6px', paddingBottom: '4px', marginBottom: '8px' },
    '.cm-lp-listmark, .cm-lp-listmark *': { color: 'var(--accent)' },
    // Control / zero-width / bidi characters are drawn visibly (docs/security.md#safe-command-templating).
    '.cm-specialChar': { color: 'var(--danger)', backgroundColor: 'rgba(255, 92, 92, 0.15)' },
    '.cm-searchMatch': { backgroundColor: 'color-mix(in srgb, var(--accent) 18%, transparent)' },
    '.cm-selectionMatch': { backgroundColor: 'rgba(95, 179, 255, 0.15)' },
    '.cm-panels': { backgroundColor: 'var(--panel)', color: 'var(--fg)' },
    '.cm-tooltip': { border: '1px solid var(--border)', backgroundColor: 'var(--panel)', color: 'var(--fg)' },
    '.cm-tooltip-autocomplete > ul': { fontFamily: 'var(--font-ui)', maxHeight: '240px' },
    '.cm-tooltip-autocomplete > ul > li[aria-selected]': { backgroundColor: 'var(--active)', color: 'var(--accent)' },
  },
  { dark: true },
);

/** Marks transactions that load content changed outside the editor (not user edits). */
export const external = Annotation.define<boolean>();

export interface EditorHooks extends LinkHooks {
  onChange: () => void;
  onSave: () => void;
}

/** Markdown parsing is skipped above these sizes (see `isHuge`). */
const HUGE_BYTES = 2 * 1024 * 1024;
const HUGE_BLOCK_LINES = 2000;

/**
 * Notes too big for live preview. The markdown parser's link handling is
 * roughly quadratic inside a single paragraph, so one long block with no
 * blank lines (an unfenced tool dump) can freeze typing even when the note
 * itself isn't large. Such notes open as plain text.
 */
export function isHuge(doc: string): boolean {
  if (doc.length > HUGE_BYTES) return true;
  let run = 0;
  let start = 0;
  while (start <= doc.length) {
    const end = doc.indexOf('\n', start);
    const line = doc.slice(start, end < 0 ? doc.length : end);
    run = line.trim() ? run + 1 : 0;
    if (run > HUGE_BLOCK_LINES) return true;
    if (end < 0) break;
    start = end + 1;
  }
  return false;
}

function extensions(hooks: EditorHooks, plain: boolean): Extension[] {
  const markdownSupport = plain
    ? []
    : [markdown({ base: markdownLanguage, codeLanguages: languages }), syntaxHighlighting(highlight), livePreview];
  return [
    highlightSpecialChars(),
    history(),
    drawSelection(),
    dropCursor(),
    rectangularSelection(),
    indentOnInput(),
    bracketMatching(),
    highlightSelectionMatches(),
    EditorView.lineWrapping,
    ...markdownSupport,
    wikilinks,
    wikilinkBehaviour(hooks),
    theme,
    keymap.of([
      { key: 'Mod-s', preventDefault: true, run: () => (hooks.onSave(), true) },
      ...defaultKeymap,
      ...historyKeymap,
      ...searchKeymap,
      indentWithTab,
    ]),
    EditorView.updateListener.of((u) => {
      if (u.docChanged && !u.transactions.some((t) => t.annotation(external))) hooks.onChange();
    }),
  ];
}

export function createState(doc: string, hooks: EditorHooks, plain = false): EditorState {
  return EditorState.create({ doc, extensions: extensions(hooks, plain) });
}

export function createView(parent: HTMLElement, doc: string, hooks: EditorHooks): EditorView {
  return new EditorView({ parent, state: createState(doc, hooks) });
}
