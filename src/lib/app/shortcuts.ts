// App-wide keyboard shortcuts. Registered in the capture phase so they win
// over editor bindings (e.g. Ctrl+L).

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

/** A keydown handler; `enabled()` is checked first (e.g. a vault is open and no dialog is). */
export function shortcutHandler(enabled: () => boolean, a: ShortcutActions) {
  return (e: KeyboardEvent) => {
    if (!(e.ctrlKey || e.metaKey) || e.altKey || !enabled()) return;
    const k = e.key.toLowerCase();
    const shift = e.shiftKey;
    const action =
      k === 'n' ? (shift ? a.newFolder : a.newNote)
      : k === 'o' && !shift ? a.openVault
      : k === 'b' && shift ? a.newBox
      : k === 'l' && !shift ? a.log
      : k === 'i' && !shift ? a.importScan
      : k === 'g' && !shift ? a.toggleSide
      : (k === 'k' || k === 'p') && !shift ? a.palette
      : k === ',' ? a.settings
      : null;
    if (!action) return;
    e.preventDefault();
    e.stopPropagation();
    action();
  };
}
