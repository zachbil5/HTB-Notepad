// Ctrl+K palette commands, built from what's open right now.
import type { BoxView } from '$lib/api';
import type { Dialog } from '$lib/state/ui.svelte';
import type { PaletteCommand } from './Palette.svelte';
import { BOXES_DIR, canDelete } from '$lib/core/paths';
import { THEMES, type FxPrefs, type ThemeId } from '$lib/components/fx/prefs.svelte';

export interface CommandContext {
  box: BoxView | null;
  /** The open note and the selected folder, offered for deleting. */
  notePath: string | null;
  targetDir: string;
  confirmDelete: (path: string, kind: 'note' | 'folder') => void;
  fx: FxPrefs;
  open: (dialog: Dialog) => void;
  openNote: (path: string) => void;
  startCreate: (kind: 'note' | 'folder') => void;
  toggleSide: () => void;
  openSummary: () => void;
  openDrill: () => void;
  openFindings: () => void;
  openShortcuts: () => void;
  pickVault: () => void;
  seed: () => void;
  addHints: () => void;
  refreshWelcome: () => void;
  importScan: () => void;
  log: () => void;
  setTheme: (id: ThemeId) => void;
  setEffects: (on: boolean) => void;
}

export function paletteCommands(c: CommandContext): PaletteCommand[] {
  const general: PaletteCommand[] = [
    { id: 'new-box', label: 'New box', hint: 'Ctrl+Shift+B', run: () => c.open('new-box') },
    { id: 'new-note', label: 'New note', hint: 'Ctrl+N', run: () => c.startCreate('note') },
    { id: 'new-folder', label: 'New folder', hint: 'Ctrl+Shift+N', run: () => c.startCreate('folder') },
    { id: 'side', label: 'Toggle side panel', hint: 'Ctrl+G', run: c.toggleSide },
    { id: 'summary', label: 'Summary: stats, techniques and playbooks', run: c.openSummary },
    { id: 'drill', label: 'Drill: five-minute recall of ports and your techniques', run: c.openDrill },
    { id: 'vault', label: 'Open another vault', hint: 'Ctrl+O', run: c.pickVault },
    { id: 'settings', label: 'Settings: theme & effects', hint: 'Ctrl+,', run: () => c.open('settings') },
    { id: 'shortcuts', label: 'Keyboard shortcuts', hint: '?', run: c.openShortcuts },
    { id: 'seed', label: 'Add missing starter files (playbooks, profiles, templates)', run: c.seed },
    { id: 'hints', label: 'Add starter hints to your playbooks (steps without hints only)', run: c.addHints },
    { id: 'welcome', label: 'Replace the Welcome page with the latest version (old one goes to .trash)', run: c.refreshWelcome },
    ...THEMES.filter((t) => t.id !== c.fx.theme).map((t) => ({
      id: `theme-${t.id}`,
      label: `Theme: ${t.label}`,
      run: () => c.setTheme(t.id),
    })),
    {
      id: 'effects',
      label: c.fx.effects ? 'Turn effects off' : 'Turn effects on',
      run: () => c.setEffects(!c.fx.effects),
    },
  ];
  // A box itself is deleted from its header (or "Delete <box>…" below).
  const deletes: PaletteCommand[] = [];
  if (c.notePath && canDelete(c.notePath)) {
    const p = c.notePath;
    deletes.push({ id: 'delete-note', label: `Delete note ${p.replace(/\.md$/i, '')}…`, run: () => c.confirmDelete(p, 'note') });
  }
  if (canDelete(c.targetDir) && !(c.box && c.targetDir === `${BOXES_DIR}/${c.box.meta.name}`)) {
    const d = c.targetDir;
    deletes.push({ id: 'delete-folder', label: `Delete folder ${d}…`, run: () => c.confirmDelete(d, 'folder') });
  }
  general.push(...deletes);
  const b = c.box;
  if (!b) return general;
  const n = b.meta.name;
  return [
    { id: 'import', label: `Import scan into ${n}`, hint: 'Ctrl+I', run: c.importScan },
    { id: 'add-service', label: `Add a service to ${n} (no scan)`, run: () => c.open('add-service') },
    { id: 'log', label: `Log to ${n} timeline`, hint: 'Ctrl+L', run: c.log },
    { id: 'notes', label: `${n}: notes`, run: () => c.openNote(b.notes) },
    { id: 'timeline', label: `${n}: timeline`, run: () => c.openNote(b.timeline) },
    { id: 'loot', label: `${n}: loot`, run: () => c.openNote(b.loot) },
    { id: 'edit-box', label: `Edit ${n} details`, run: () => c.open('edit-box') },
    { id: 'delete-box', label: `Delete ${n}…`, run: () => c.open('delete-box') },
    { id: 'export', label: `Export ${n} writeup`, run: () => c.open('export') },
    { id: 'findings', label: `${n}: findings`, run: c.openFindings },
    ...(b.retro ? [{ id: 'retro', label: `${n}: retrospective`, run: () => c.openNote(b.retro!) }] : []),
    ...general,
  ];
}
