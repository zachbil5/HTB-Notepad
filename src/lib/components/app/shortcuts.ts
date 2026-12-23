// Every keyboard shortcut, in one table (docs/features.md#keyboard-shortcuts): the app-wide ones
// run from `shortcutHandler`, and the "?" sheet lists all of them, so the
// sheet can't drift from what the keys do. App shortcuts are registered in
// the capture phase so they win over editor bindings (e.g. Ctrl+L).

export interface ShortcutActions {
  newNote: () => void;
  newFolder: () => void;
  openVault: () => void;
  newBox: () => void;
  log: () => void;
  importScan: () => void;
  toggleSide: () => void;
  palette: () => void;
  settings: () => void;
}

export interface Shortcut {
  group: 'Anywhere' | 'In a box' | 'In a note' | 'Drill' | 'Dialogs';
  keys: string;
  label: string;
  /** The Ctrl/Cmd combinations that run `action` (lowercase key). */
  match?: { key: string; shift: boolean }[];
  /** The app action it runs; shortcuts without one are handled where they apply. */
  action?: keyof ShortcutActions;
}

const ctrl = (key: string, shift = false) => ({ key, shift });

export const SHORTCUTS: Shortcut[] = [
  { group: 'Anywhere', keys: 'Ctrl+K', label: 'Search notes and run any command (also Ctrl+P)', match: [ctrl('k'), ctrl('p')], action: 'palette' },
  { group: 'Anywhere', keys: 'Ctrl+Shift+B', label: 'New box', match: [ctrl('b', true)], action: 'newBox' },
  { group: 'Anywhere', keys: 'Ctrl+N', label: 'New note in the selected folder', match: [ctrl('n')], action: 'newNote' },
  { group: 'Anywhere', keys: 'Ctrl+Shift+N', label: 'New folder', match: [ctrl('n', true)], action: 'newFolder' },
  { group: 'Anywhere', keys: 'Ctrl+O', label: 'Open another vault', match: [ctrl('o')], action: 'openVault' },
  { group: 'Anywhere', keys: 'Ctrl+,', label: 'Theme and effects', match: [ctrl(','), ctrl(',', true)], action: 'settings' },
  { group: 'Anywhere', keys: '?', label: 'This list of shortcuts' },
  { group: 'In a box', keys: 'Ctrl+L', label: 'Log to the timeline: a lead, dead end, command or output', match: [ctrl('l')], action: 'log' },
  { group: 'In a box', keys: 'Ctrl+I', label: 'Import nmap output', match: [ctrl('i')], action: 'importScan' },
  { group: 'In a box', keys: 'Ctrl+G', label: 'Show or hide the side panel', match: [ctrl('g')], action: 'toggleSide' },
  { group: 'In a note', keys: 'Ctrl+S', label: 'Save now (it also saves as you type)' },
  { group: 'In a note', keys: 'Ctrl+F', label: 'Find in the note' },
  { group: 'In a note', keys: 'Ctrl+click', label: 'Open a [[link]], or create it as a technique note' },
  { group: 'Drill', keys: 'Space', label: 'Show the answer' },
  { group: 'Drill', keys: '1 to 4', label: 'Grade it: Again, Hard, Good, Easy' },
  { group: 'Dialogs', keys: 'Esc', label: 'Close' },
  { group: 'Dialogs', keys: 'Ctrl+Enter', label: 'Save the log entry' },
];

/** A keydown handler; `enabled()` is checked first (e.g. a vault is open and no dialog is). */
export function shortcutHandler(enabled: () => boolean, a: ShortcutActions) {
  return (e: KeyboardEvent) => {
    if (!(e.ctrlKey || e.metaKey) || e.altKey || !enabled()) return;
    const k = e.key.toLowerCase();
    const s = SHORTCUTS.find((x) => x.action && x.match?.some((m) => m.key === k && m.shift === e.shiftKey));
    if (!s?.action) return;
    e.preventDefault();
    e.stopPropagation();
    a[s.action]();
  };
}

/** Whether a key press is "?" outside anything you type into. */
export function isHelpKey(e: KeyboardEvent): boolean {
  if (e.key !== '?' || e.ctrlKey || e.metaKey || e.altKey) return false;
  const t = e.target as HTMLElement | null;
  return !(t && (t.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(t.tagName)));
}
