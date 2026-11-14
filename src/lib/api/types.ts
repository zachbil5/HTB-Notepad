// Types of the data exchanged with the Rust commands. They mirror the serde
// structs field for field; the `api_types_match_rust_json` test checks that.
export type Entry =
  | { kind: 'dir'; name: string; path: string; isBox: boolean; children: Entry[] }
  | { kind: 'file'; name: string; path: string };

import type { Difficulty, LogKind, Os, Phase, Profile } from '$lib/core/schema';
export type { Difficulty, LogKind, Os, Phase, Profile };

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
  /** The profile's HOSTS_CMD rendered for this box (null without an IP and a hostname). */
  hostsCmd: string | null;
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

/** One box's usage (box_usage): what it linked, worked through and found. Loot is counts only. */
export interface BoxUsage {
  meta: BoxMeta;
  techniques: { path: string; title: string }[];
  playbooks: { id: string; title: string; path: string; steps: number; done: number; found: number; skipped: number }[];
  services: ServiceSummary[];
  loot: { credentials: number; users: number; hashes: number; cracked: number; userFlag: boolean; rootFlag: boolean };
  timeline: { entries: number; findings: number; deadEnds: number };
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


export interface VaultInfo {
  name: string;
  /** True when the folder was empty and we created the standard layout. */
  scaffolded: boolean;
}
