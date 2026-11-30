// The sidebar's fixed sections: the vault layout (core/paths LAYOUT) with a
// label and icon each, in the order they're drawn. Not here: which paths are
// part of the layout (paths.ts, checked against Rust) or how rows look.
import type { Entry } from '$lib/api';
import { LAYOUT } from '$lib/core/paths';
import type { IconName } from '$lib/components/common/Icon.svelte';

export interface Section {
  entry: Entry;
  label: string;
  icon: IconName;
}

const LOOK: Record<string, { label: string; icon: IconName }> = {
  boxes: { label: 'Boxes', icon: 'box' },
  playbooks: { label: 'Playbooks', icon: 'book' },
  profiles: { label: 'Profiles', icon: 'terminal' },
  techniques: { label: 'Techniques', icon: 'bolt' },
  templates: { label: 'Templates', icon: 'template' },
  'welcome.md': { label: 'Welcome', icon: 'home' },
};

/** Sections drawn above the Summary and Drill rows: the getting-started page first. */
const TOP = new Set(['welcome.md']);

/**
 * Split the top level of the tree into the fixed sections (`top` goes above
 * the Summary and Drill rows, `sections` below them) and everything else.
 */
export function splitTree(tree: Entry[]): { top: Section[]; sections: Section[]; rest: Entry[] } {
  const byName = new Map(tree.map((e) => [e.name.toLowerCase(), e]));
  const sections: Section[] = [];
  for (const path of LAYOUT) {
    const entry = byName.get(path.toLowerCase());
    if (entry) sections.push({ entry, ...LOOK[path.toLowerCase()] });
  }
  const pinned = new Set(sections.map((s) => s.entry));
  const isTop = (s: Section) => TOP.has(s.entry.name.toLowerCase());
  return { top: sections.filter(isTop), sections: sections.filter((s) => !isTop(s)), rest: tree.filter((e) => !pinned.has(e)) };
}
