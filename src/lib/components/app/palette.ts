// Ctrl+K palette commands, built from what's open right now.
import type { BoxView } from '$lib/api';
import type { Dialog } from '$lib/state/ui.svelte';
import type { PaletteCommand } from './Palette.svelte';
import { THEMES, type FxPrefs, type ThemeId } from '$lib/components/fx/prefs.svelte';

export interface CommandContext {
  box: BoxView | null;
  fx: FxPrefs;
  open: (dialog: Dialog) => void;
  openNote: (path: string) => void;
  startCreate: (kind: 'note' | 'folder') => void;
  toggleSide: () => void;
  pickVault: () => void;
  seed: () => void;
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
    { id: 'progress', label: 'Progress & techniques', run: () => c.open('progress') },
    { id: 'vault', label: 'Open another vault', hint: 'Ctrl+O', run: c.pickVault },
    { id: 'settings', label: 'Settings: theme & effects', hint: 'Ctrl+,', run: () => c.open('settings') },
    { id: 'seed', label: 'Add missing starter files (playbooks, profiles, templates)', run: c.seed },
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
  const b = c.box;
  if (!b) return general;
  const n = b.meta.name;
  return [
    { id: 'import', label: `Import scan into ${n}`, hint: 'Ctrl+I', run: c.importScan },
    { id: 'log', label: `Log to ${n} timeline`, hint: 'Ctrl+L', run: c.log },
    { id: 'notes', label: `${n}: notes`, run: () => c.openNote(b.notes) },
    { id: 'timeline', label: `${n}: timeline`, run: () => c.openNote(b.timeline) },
    { id: 'loot', label: `${n}: loot`, run: () => c.openNote(b.loot) },
    { id: 'edit-box', label: `Edit ${n} details`, run: () => c.open('edit-box') },
    { id: 'delete-box', label: `Delete ${n}…`, run: () => c.open('delete-box') },
    { id: 'export', label: `Export ${n} writeup`, run: () => c.open('export') },
    ...(b.retro ? [{ id: 'retro', label: `${n}: retrospective`, run: () => c.openNote(b.retro!) }] : []),
    ...general,
  ];
}
