// Tauri isolation hook (DESIGN §6.4). Every IPC message from the main webview
// passes through this sandboxed iframe before reaching Rust. Anything that is not
// one of the app's own commands is rejected, so injected script cannot reach
// plugin commands even if a capability were misconfigured.
const ALLOWED = new Set([
  'pick_vault',
  'open_last_vault',
  'list_tree',
  'read_note',
  'write_note',
  'create_note',
  'create_folder',
  'create_box',
  'get_box',
  'update_box',
  'append_timeline',
  'close_window',
]);

window.__TAURI_ISOLATION_HOOK__ = (payload) => {
  if (!payload || typeof payload.cmd !== 'string' || !ALLOWED.has(payload.cmd)) {
    throw new Error('blocked IPC command: ' + (payload && payload.cmd));
  }
  return payload;
};
