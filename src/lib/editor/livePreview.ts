// Obsidian-style live preview: markdown syntax marks are hidden unless the
// cursor is on the line, and block elements get line-level styling.
// Only visible ranges are processed, so cost scales with the viewport, not the note.
import { syntaxTree } from '@codemirror/language';
import type { Range } from '@codemirror/state';
import {
  Decoration,
  type DecorationSet,
  EditorView,
  MatchDecorator,
  ViewPlugin,
  type ViewUpdate,
} from '@codemirror/view';

const hidden = Decoration.replace({});
const linkText = Decoration.mark({ class: 'cm-lp-link' });
const listMark = Decoration.mark({ class: 'cm-lp-listmark' });
const lineDecos = new Map<string, Decoration>();

function lineDeco(cls: string): Decoration {
  let d = lineDecos.get(cls);
  if (!d) {
    d = Decoration.line({ class: cls });
    lineDecos.set(cls, d);
  }
  return d;
}

function build(view: EditorView): DecorationSet {
  const { state } = view;
  const doc = state.doc;
  const lineNo = (pos: number) => doc.lineAt(pos).number;

  // Selection as inclusive line intervals; a construct is "active" (shown raw)
  // when any of its lines overlaps a selection.
  const sel = state.selection.ranges.map((r) => [lineNo(r.from), lineNo(r.to)] as const);
  const active = (from: number, to: number) => {
    const a = lineNo(from);
    const b = lineNo(to);
    return sel.some(([s, e]) => s <= b && e >= a);
  };

  const out: Range<Decoration>[] = [];
  // Replace decorations from a plugin must not span line breaks.
  const hide = (from: number, to: number) => {
    if (to > from && lineNo(from) === lineNo(to)) out.push(hidden.range(from, to));
  };
  const eachLine = (from: number, to: number, cls: (i: number, first: number, last: number) => string) => {
    const first = lineNo(from);
    const last = lineNo(to);
    for (let i = first; i <= last; i++) out.push(lineDeco(cls(i, first, last)).range(doc.line(i).from));
  };
  const nextIsSpace = (pos: number) => doc.sliceString(pos, pos + 1) === ' ';

  // YAML frontmatter at the top of the note: style as a properties block and
  // keep markdown rules (e.g. "---" setext headings) from touching it.
  let fmEnd = -1;
  if (doc.lines > 1 && doc.line(1).text === '---') {
    for (let i = 2; i <= Math.min(doc.lines, 500); i++) {
      const t = doc.line(i).text;
      if (t === '---' || t === '...') {
        fmEnd = doc.line(i).to;
        eachLine(0, fmEnd, (n, first, last) =>
          n === first ? 'cm-lp-fm cm-lp-fm-start' : n === last ? 'cm-lp-fm cm-lp-fm-end' : 'cm-lp-fm',
        );
        break;
      }
    }
  }

  const tree = syntaxTree(state);
  for (const { from, to } of view.visibleRanges) {
    tree.iterate({
      from,
      to,
      enter: (node) => {
        if (node.from < fmEnd) return node.to <= fmEnd ? false : undefined;
        const name = node.name;
        const heading = /^(?:ATX|Setext)Heading(\d)$/.exec(name);
        if (heading) {
          out.push(lineDeco(`cm-lp-h cm-lp-h${heading[1]}`).range(doc.lineAt(node.from).from));
          return;
        }
        switch (name) {
          case 'HeaderMark': {
            const parent = node.node.parent;
            if (!parent || !parent.name.startsWith('ATX') || active(node.from, node.to)) break;
            const atLineStart = node.from === doc.lineAt(node.from).from;
            hide(node.from, atLineStart && nextIsSpace(node.to) ? node.to + 1 : node.to);
            break;
          }
          case 'EmphasisMark':
          case 'StrikethroughMark':
          case 'CodeMark': {
            const parent = node.node.parent;
            if (!parent) break;
            if (name === 'CodeMark' && parent.name !== 'InlineCode') break; // keep code fences visible
            if (!active(parent.from, parent.to)) hide(node.from, node.to);
            break;
          }
          case 'QuoteMark':
            if (!active(node.from, node.to)) hide(node.from, nextIsSpace(node.to) ? node.to + 1 : node.to);
            break;
          case 'Blockquote':
            eachLine(node.from, node.to, () => 'cm-lp-quote');
            break;
          case 'FencedCode':
            eachLine(node.from, node.to, (i, first, last) =>
              i === first ? 'cm-lp-code cm-lp-code-start' : i === last ? 'cm-lp-code cm-lp-code-end' : 'cm-lp-code',
            );
            return false; // nothing inside a code block needs live-preview treatment
          case 'HorizontalRule':
            if (!active(node.from, node.to)) {
              out.push(lineDeco('cm-lp-hr').range(doc.lineAt(node.from).from));
              hide(node.from, node.to);
            }
            break;
          case 'ListMark':
            if (node.to > node.from) out.push(listMark.range(node.from, node.to));
            break;
          case 'Link': {
            if (active(node.from, node.to)) break;
            // Only inline links: [text](url). Reference-style and [[wikilinks]] stay raw.
            const marks = node.node.getChildren('LinkMark');
            if (marks.length < 3 || doc.sliceString(marks[0].from, marks[0].to) !== '[') break;
            if (doc.sliceString(marks[1].from, marks[2].to) !== '](') break;
            hide(marks[0].from, marks[0].to);
            if (marks[1].from > marks[0].to) out.push(linkText.range(marks[0].to, marks[1].from));
            hide(marks[1].from, node.to);
            break;
          }
        }
      },
    });
  }
  return Decoration.set(out, true);
}

export const livePreview = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = build(view);
    }
    update(u: ViewUpdate) {
      if (u.docChanged || u.viewportChanged || u.selectionSet || syntaxTree(u.startState) !== syntaxTree(u.state)) {
        this.decorations = build(u.view);
      }
    }
  },
  { decorations: (v) => v.decorations },
);

// [[Wikilinks]] styling (linking/backlinks arrive in M3).
const wikiMatcher = new MatchDecorator({
  regexp: /\[\[[^[\]\n]+\]\]/g,
  decoration: Decoration.mark({ class: 'cm-lp-wikilink', attributes: { title: 'Ctrl+click to open' } }),
});

export const wikilinks = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = wikiMatcher.createDeco(view);
    }
    update(u: ViewUpdate) {
      this.decorations = wikiMatcher.updateDeco(u, this.decorations);
    }
  },
  { decorations: (v) => v.decorations },
);
