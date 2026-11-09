// Typed wrappers around the Rust commands. The frontend has no direct
// filesystem access: every vault operation goes through these.
import { invoke } from '@tauri-apps/api/core';

export type Entry =
  | { kind: 'dir'; name: string; path: string; isBox: boolean; children: Entry[] }
  | { kind: 'file'; name: string; path: string };

export type Phase = 'recon' | 'enum' | 'foothold' | 'privesc' | 'retro';
export type Os = 'linux' | 'windows' | 'other';
export type Difficulty = 'easy' | 'medium' | 'hard' | 'insane' | 'unknown';
export type Profile = 'parrot' | 'kali';
export type LogKind = 'note' | 'finding' | 'dead-end' | 'command' | 'output';

export interface BoxMeta {
  name: string;
  ip: string | null;
  domain: string | null;
  hosts: string[];
  os: Os;
  difficulty: Difficulty;
  phase: Phase;
  profile: Profile;
  /** ISO timestamp when marked owned, or null. */
  userOwned: string | null;
  rootOwned: string | null;
  retired: boolean;
  created: string | null;
  vars: Record<string, string>;
}

export interface BoxView {
  meta: BoxMeta;
  notes: string;
  timeline: string;
  loot: string;
  services: ServiceSummary[];
  /** boxes/<Name>/retro.md once the retrospective exists. */
  retro: string | null;
}

export interface TechniqueUsage {
  path: string;
  title: string;
  boxes: string[];
}

export interface Progress {
  boxes: BoxMeta[];
  broken: [string, string][];
  techniques: TechniqueUsage[];
}

export interface ExportOptions {
  services: boolean;
  timeline: boolean;
  retro: boolean;
}

export interface ExportPreview {
  text: string;
  redactions: number;
  /** What was redacted: [kind, count]. */
  kinds: [string, number][];
  /** Lines worth checking by hand before publishing. */
  warnings: string[];
  fileName: string;
}

export interface ServiceSummary {
  path: string;
  port: number;
  proto: string;
  service: string;
  banner: string;
}

export interface ScanService {
  port: number;
  proto: string;
  service: string;
  product: string;
  version: string;
  extra: string;
}

export interface ScanPreview {
  format: 'xml' | 'normal' | 'grepable';
  hosts: { ip: string | null; hostnames: string[]; services: ScanService[] }[];
}

export interface ImportResult {
  host: string | null;
  created: number;
  updated: number;
  scanNote: string | null;
}

export type StepState = 'todo' | 'done' | 'skipped' | 'found';

export interface Rendered {
  text: string;
  /** Variables with no value yet (left as {{NAME}}). */
  missing: string[];
  /** Variables whose values were single-quoted for the shell. */
  quoted: string[];
}

export interface RefView {
  id: string;
  title: string;
  known: boolean;
  available: boolean;
  retiredOnly: boolean;
}

export interface StepView {
  id: string;
  key: string;
  ask: string;
  why: string;
  learn: RefView[];
  template: string;
  cmd: Rendered | null;
  state: StepState;
}

export interface PlaybookView {
  id: string;
  title: string;
  path: string;
  steps: StepView[];
}

export interface Guide {
  context: 'box' | 'service';
  stateNote: string;
  service: ServiceSummary | null;
  playbooks: PlaybookView[];
  installed: boolean;
  errors: string[];
}

export interface InboxFile {
  name: string;
  size: number;
  rejected: string | null;
}

export interface InboxStatus {
  path: string | null;
  files: InboxFile[];
  error: string | null;
}

export interface SearchHit {
  path: string;
  title: string;
  boxName: string | null;
  /** Matched text; highlighted terms are wrapped in \u0002 ... \u0003. */
  snippet: string;
}

export interface Backlink {
  path: string;
  title: string;
  boxName: string | null;
  line: string;
}

export interface Credential {
  service: string;
  username: string;
  secret: string;
  source: string;
}

export interface HashEntry {
  user: string;
  hash: string;
  kind: string;
  cracked: string;
}

export interface Loot {
  credentials: Credential[];
  users: string[];
  hashes: HashEntry[];
  userFlag: string;
  rootFlag: string;
}

export interface LootView {
  loot: Loot;
  path: string;
  /** Milestones ticked automatically because a flag was added. */
  owned: string[];
}

export interface NewBox {
  name: string;
  ip: string;
  domain: string;
  hosts: string[];
  os: Os;
  difficulty: Difficulty;
  profile: Profile;
  vars: Record<string, string>;
}

export type BoxPatch = Partial<{
  ip: string;
  domain: string;
  hosts: string[];
  os: Os;
  difficulty: Difficulty;
  profile: Profile;
  phase: Phase;
  userOwned: boolean;
  rootOwned: boolean;
  retired: boolean;
  vars: Record<string, string>;
}>;

/** Path of the box a vault path belongs to (`boxes/<Name>/...`), if any. */
export function boxOf(path: string | null | undefined): string | null {
  return (path && /^boxes\/([^/]+)\//.exec(path)?.[1]) || null;
}

export interface VaultInfo {
  name: string;
  /** True when the folder was empty and we created the standard layout. */
  scaffolded: boolean;
}

export const api = {
  pickVault: () => invoke<VaultInfo | null>('pick_vault'),
  openLastVault: () => invoke<VaultInfo | null>('open_last_vault'),
  listTree: () => invoke<Entry[]>('list_tree'),
  readNote: (path: string) => invoke<string>('read_note', { path }),
  writeNote: (path: string, content: string) => invoke<void>('write_note', { path, content }),
  createNote: (parent: string, name: string) => invoke<string>('create_note', { parent, name }),
  createFolder: (parent: string, name: string) => invoke<string>('create_folder', { parent, name }),
  createBox: (input: NewBox) => invoke<BoxView>('create_box', { input }),
  getBox: (name: string) => invoke<BoxView>('get_box', { name }),
  updateBox: (name: string, patch: BoxPatch) => invoke<BoxView>('update_box', { name, patch }),
  appendTimeline: (name: string, kind: LogKind, text: string) =>
    invoke<void>('append_timeline', { name, kind, text }),
  previewScan: (text: string) => invoke<ScanPreview>('preview_scan', { text }),
  importScan: (name: string, text: string) => invoke<ImportResult>('import_scan', { name, text }),
  getGuide: (name: string, path: string) => invoke<Guide>('get_guide', { name, path }),
  setStepState: (path: string, key: string, stepState: StepState) =>
    invoke<void>('set_step_state', { path, key, stepState }),
  setStepCommand: (playbook: string, step: string, cmd: string) =>
    invoke<void>('set_step_command', { playbook, step, cmd }),
  seedPlaybooks: () => invoke<number>('seed_playbooks'),
  openReference: (id: string, name: string | null) => invoke<void>('open_reference', { id, name }),
  pickInbox: () => invoke<InboxStatus | null>('pick_inbox'),
  listInbox: () => invoke<InboxStatus>('list_inbox'),
  previewInbox: (file: string) => invoke<ScanPreview>('preview_inbox', { file }),
  importInbox: (name: string, file: string) => invoke<ImportResult>('import_inbox', { name, file }),
  search: (query: string) => invoke<SearchHit[]>('search', { query }),
  backlinks: (path: string) => invoke<Backlink[]>('backlinks', { path }),
  resolveLink: (target: string) => invoke<string | null>('resolve_link', { target }),
  getLoot: (name: string) => invoke<LootView>('get_loot', { name }),
  saveLoot: (name: string, loot: Loot) => invoke<LootView>('save_loot', { name, loot }),
  getProgress: () => invoke<Progress>('get_progress'),
  exportPreview: (name: string, options: ExportOptions) => invoke<ExportPreview>('export_preview', { name, options }),
  exportSave: (name: string, options: ExportOptions) => invoke<string | null>('export_save', { name, options }),
  closeWindow: () => invoke<void>('close_window'),
};

/** Every note in the tree as { path, name } (name = file name without .md). */
export function flattenNotes(entries: Entry[], out: { path: string; name: string }[] = []) {
  for (const e of entries) {
    if (e.kind === 'dir') flattenNotes(e.children, out);
    else out.push({ path: e.path, name: e.name.replace(/\.md$/i, '') });
  }
  return out;
}

export function errorMessage(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
