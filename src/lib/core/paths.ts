// Vault layout as seen by the UI. The Rust side owns the layout; these must
// match src-tauri (checked by the `schema_matches_frontend` test). Prefer the
// paths in BoxView (notes, timeline, loot, retro) over building them here.

export const BOXES_DIR = 'boxes';
export const TECHNIQUES_DIR = 'techniques';
export const TECHNIQUE_TEMPLATE = 'templates/technique.md';

/** A box's main note, for places that only have the box name. */
export const boxNotesPath = (name: string) => `${BOXES_DIR}/${name}/box.md`;

/** Name of the box a vault path belongs to (`boxes/<Name>/...`), if any. */
export function boxOf(path: string | null | undefined): string | null {
  if (!path?.startsWith(`${BOXES_DIR}/`)) return null;
  const name = path.slice(BOXES_DIR.length + 1).split('/');
  return name.length > 1 && name[0] ? name[0] : null;
}
