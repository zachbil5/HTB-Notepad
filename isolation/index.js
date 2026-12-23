// Tauri isolation hook (docs/security.md#webview-hardening). Every IPC message from the main webview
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
  'delete_entry',
  'create_box',
  'get_box',
  'update_box',
  'delete_box',
  'append_timeline',
  'preview_scan',
  'import_scan',
  'add_service',
  'get_guide',
  'set_step_state',
  'set_step_command',
  'reveal_hint',
  'add_starter_hints',
  'refresh_welcome',
  'getting_started',
  'retro_lessons',
  'promote_lesson',
  'drill_overview',
  'drill_session',
  'grade_card',
  'box_findings',
  'set_finding',
  'save_finding',
  'delete_finding',
  'seed_playbooks',
  'open_reference',
  'pick_inbox',
  'list_inbox',
  'preview_inbox',
  'import_inbox',
  'preview_evidence',
  'add_evidence',
  'preview_inbox_evidence',
  'add_inbox_evidence',
  'search',
  'backlinks',
  'resolve_link',
  'get_loot',
  'save_loot',
  'vault_summary',
  'box_usage',
  'export_preview',
  'export_save',
  'close_window',
]);

// For the cold-start benchmark (DESIGN.md#performance-budgets): when the hook became available.
// Optional: the security tests run this file where there is no `performance`.
globalThis.performance?.mark('startup:isolation-hook-set');

window.__TAURI_ISOLATION_HOOK__ = (payload) => {
  if (!payload || typeof payload.cmd !== 'string' || !ALLOWED.has(payload.cmd)) {
    throw new Error('blocked IPC command: ' + (payload && payload.cmd));
  }
  return payload;
};
