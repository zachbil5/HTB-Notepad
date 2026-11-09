// Helpers for the vault tree returned by `list_tree`.
import type { Entry } from '$lib/api';

/** Every note in the tree as { path, name } (name = file name without .md). */
export function flattenNotes(entries: Entry[], out: { path: string; name: string }[] = []) {
  for (const e of entries) {
    if (e.kind === 'dir') flattenNotes(e.children, out);
    else out.push({ path: e.path, name: e.name.replace(/\.md$/i, '') });
  }
  return out;
}
