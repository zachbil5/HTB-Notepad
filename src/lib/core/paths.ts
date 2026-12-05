// Vault layout as seen by the UI. The Rust side owns the layout; these must
// match src-tauri (checked by the `schema_matches_frontend` test). Prefer the
// paths in BoxView (notes, timeline, loot, retro) over building them here.

export const BOXES_DIR = 'boxes';
export const TECHNIQUES_DIR = 'techniques';
export const TECHNIQUE_TEMPLATE = 'templates/technique.md';

/** The fixed top-level layout the app creates; it can't be deleted (Rust refuses too). */
/** The getting-started page at the vault root. */
export const WELCOME_NOTE = 'Welcome.md';
export const LAYOUT = ['boxes', 'playbooks', 'profiles', 'techniques', 'templates', 'Welcome.md'];

/** Part of the fixed layout? Without case, as Windows paths are. */
export const isLayout = (path: string) => LAYOUT.some((l) => l.toLowerCase() === path.toLowerCase());

/** A box's box.md (deleting it would unmake the box; delete the box instead). */
export const isBoxNotes = (path: string) => {
  const p = path.split('/');
  return p.length === 3 && p[0].toLowerCase() === BOXES_DIR && p[2].toLowerCase() === 'box.md';
};

/** May the tree delete this note or folder? */
export const canDelete = (path: string) => !!path && !isLayout(path) && !isBoxNotes(path);

/** A box's main note, for places that only have the box name. */
export const boxNotesPath = (name: string) => `${BOXES_DIR}/${name}/box.md`;

/** Name of the box a vault path belongs to (`boxes/<Name>/...`), if any. */
export function boxOf(path: string | null | undefined): string | null {
  if (!path?.startsWith(`${BOXES_DIR}/`)) return null;
  const name = path.slice(BOXES_DIR.length + 1).split('/');
  return name.length > 1 && name[0] ? name[0] : null;
}
