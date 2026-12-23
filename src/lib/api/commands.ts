// Typed calls to the Rust commands (docs/security.md#webview-hardening). The webview has no direct
// filesystem access: every vault operation goes through these.
import { invoke } from '@tauri-apps/api/core';
import type {
  Backlink,
  BoxPatch,
  BoxFindings,
  BoxView,
  Card,
  Check,
  Drill,
  Grade,
  Graded,
  Entry,
  EvidenceInput,
  EvidencePreview,
  EvidenceResult,
  ExportOptions,
  ExportPreview,
  FindingInput,
  Guide,
  ImportResult,
  InboxStatus,
  Lessons,
  LogKind,
  Loot,
  LootView,
  NewBox,
  Summary,
  BoxUsage,
  ScanPreview,
  ServiceSummary,
  SearchHit,
  Severity,
  StepState,
  VaultInfo,
} from './types';

export const api = {
  pickVault: () => invoke<VaultInfo | null>('pick_vault'),
  openLastVault: () => invoke<VaultInfo | null>('open_last_vault'),
  listTree: () => invoke<Entry[]>('list_tree'),
  readNote: (path: string) => invoke<string>('read_note', { path }),
  writeNote: (path: string, content: string) => invoke<void>('write_note', { path, content }),
  createNote: (parent: string, name: string) => invoke<string>('create_note', { parent, name }),
  createFolder: (parent: string, name: string) => invoke<string>('create_folder', { parent, name }),
  /** Move a note or folder to the vault's .trash/; resolves to where it went. */
  deleteEntry: (path: string) => invoke<string>('delete_entry', { path }),
  createBox: (input: NewBox) => invoke<BoxView>('create_box', { input }),
  getBox: (name: string) => invoke<BoxView>('get_box', { name }),
  updateBox: (name: string, patch: BoxPatch) => invoke<BoxView>('update_box', { name, patch }),
  /** Moves the box folder to the vault's .trash/; resolves to where it went. */
  deleteBox: (name: string) => invoke<string>('delete_box', { name }),
  appendTimeline: (name: string, kind: LogKind, text: string) =>
    invoke<void>('append_timeline', { name, kind, text }),
  previewScan: (text: string) => invoke<ScanPreview>('preview_scan', { text }),
  importScan: (name: string, text: string) => invoke<ImportResult>('import_scan', { name, text }),
  addService: (name: string, port: number, proto: string, service: string) =>
    invoke<ServiceSummary>('add_service', { name, port, proto, service }),
  getGuide: (name: string, path: string) => invoke<Guide>('get_guide', { name, path }),
  setStepState: (path: string, key: string, stepState: StepState) =>
    invoke<void>('set_step_state', { path, key, stepState }),
  setStepCommand: (playbook: string, step: string, cmd: string) =>
    invoke<void>('set_step_command', { playbook, step, cmd }),
  revealHint: (path: string, key: string, rung: number) => invoke<void>('reveal_hint', { path, key, rung }),
  seedPlaybooks: () => invoke<number>('seed_playbooks'),
  addStarterHints: () => invoke<number>('add_starter_hints'),
  refreshWelcome: () => invoke<boolean>('refresh_welcome'),
  gettingStarted: () => invoke<Check[]>('getting_started'),
  retroLessons: (name: string) => invoke<Lessons>('retro_lessons', { name }),
  promoteLesson: (name: string, text: string, playbook: string, step: string | null) =>
    invoke<string>('promote_lesson', { name, text, playbook, step }),
  drillOverview: () => invoke<Drill>('drill_overview'),
  drillSession: (deck: string) => invoke<Card[]>('drill_session', { deck }),
  gradeCard: (id: string, grade: Grade) => invoke<Graded>('grade_card', { id, grade }),
  boxFindings: (name: string) => invoke<BoxFindings>('box_findings', { name }),
  setFinding: (path: string, finding: string, control: string, severity: Severity | null) =>
    invoke<void>('set_finding', { path, finding, control, severity }),
  saveFinding: (name: string, index: number | null, finding: FindingInput) =>
    invoke<void>('save_finding', { name, index, finding }),
  deleteFinding: (name: string, index: number) => invoke<void>('delete_finding', { name, index }),
  openReference: (id: string, name: string | null) => invoke<void>('open_reference', { id, name }),
  pickInbox: () => invoke<InboxStatus | null>('pick_inbox'),
  listInbox: () => invoke<InboxStatus>('list_inbox'),
  previewInbox: (file: string) => invoke<ScanPreview>('preview_inbox', { file }),
  importInbox: (name: string, file: string) => invoke<ImportResult>('import_inbox', { name, file }),
  previewEvidence: (name: string, text: string) => invoke<EvidencePreview>('preview_evidence', { name, text }),
  addEvidence: (name: string, text: string, input: EvidenceInput) =>
    invoke<EvidenceResult>('add_evidence', { name, text, input }),
  previewInboxEvidence: (name: string, file: string) =>
    invoke<EvidencePreview>('preview_inbox_evidence', { name, file }),
  addInboxEvidence: (name: string, file: string, input: EvidenceInput) =>
    invoke<EvidenceResult>('add_inbox_evidence', { name, file, input }),
  search: (query: string) => invoke<SearchHit[]>('search', { query }),
  backlinks: (path: string) => invoke<Backlink[]>('backlinks', { path }),
  resolveLink: (target: string) => invoke<string | null>('resolve_link', { target }),
  getLoot: (name: string) => invoke<LootView>('get_loot', { name }),
  saveLoot: (name: string, loot: Loot) => invoke<LootView>('save_loot', { name, loot }),
  vaultSummary: () => invoke<Summary>('vault_summary'),
  boxUsage: (name: string) => invoke<BoxUsage>('box_usage', { name }),
  exportPreview: (name: string, options: ExportOptions) => invoke<ExportPreview>('export_preview', { name, options }),
  exportSave: (name: string, options: ExportOptions) => invoke<string | null>('export_save', { name, options }),
  closeWindow: () => invoke<void>('close_window'),
};
