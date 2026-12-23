// Masking helpers for the loot view: secrets stay hidden until you reveal
// them one at a time (docs/features.md#loot).
import { SvelteSet } from 'svelte/reactivity';

/** Which secrets are currently shown, by id. */
export function createReveal() {
  const shown = new SvelteSet<string>();
  return {
    has: (id: string) => shown.has(id),
    toggle: (id: string) => (shown.has(id) ? shown.delete(id) : shown.add(id)),
  };
}

/** Dots instead of a secret (length hint only, capped). */
export const mask = (s: string) => (s ? '•'.repeat(Math.min(Math.max(s.length, 6), 12)) : '');

const HEX32 = /^[0-9a-f]{32}$/i;
/** A gentle warning when a flag doesn't look like one. */
export const flagHint = (f: string) => (f && !HEX32.test(f) ? 'HTB flags are usually 32 hex characters' : '');
