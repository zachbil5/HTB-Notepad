// Types of the data exchanged with the Rust commands. They mirror the serde
// structs field for field; the `api_types_match_rust_json` test checks that.
export type Entry =
  | { kind: 'dir'; name: string; path: string; isBox: boolean; children: Entry[] }
  | { kind: 'file'; name: string; path: string };

import type { Difficulty, LogKind, Os, Phase, Profile, Severity } from '$lib/core/schema';
export type { Difficulty, LogKind, Os, Phase, Profile, Severity };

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


export interface TechniqueRef {
  path: string;
  title: string;
}

/** A playbook a box worked through: marked steps, summed over its notes. */
export interface PlaybookUsage {
  id: string;
  title: string;
  path: string;
  steps: number;
  done: number;
  found: number;
  skipped: number;
  foundAsks: string[];
  /** Finished steps with a hint ladder, solved without a hint. */
  cold: number;
  /** Finished steps with a hint ladder that needed one or more rungs. */
  hinted: number;
  /** Rungs revealed, finished steps or not. */
  hints: number;
}

/** Loot as counts only: no value is ever sent for stats. */
export interface LootTally {
  credentials: number;
  users: number;
  hashes: number;
  cracked: number;
  userFlag: boolean;
  rootFlag: boolean;
}

export interface TimelineTally {
  entries: number;
  leads: number;
  deadEnds: number;
}

/** One box's usage (box_usage): what it linked, worked through and found. */
export interface BoxUsage {
  meta: BoxMeta;
  techniques: TechniqueRef[];
  playbooks: PlaybookUsage[];
  services: ServiceSummary[];
  loot: LootTally;
  timeline: TimelineTally;
}

export interface Count {
  label: string;
  count: number;
}

export interface TimeStats {
  owned: number;
  median: string | null;
  fastest: string | null;
}

export interface BoxRow {
  meta: BoxMeta;
  timeToUser: string | null;
  timeToRoot: string | null;
}

export interface TechniqueCount {
  path: string;
  title: string;
  boxes: number;
}

export interface PlaybookTotal {
  id: string;
  title: string;
  path: string;
  boxes: number;
  done: number;
  found: number;
  skipped: number;
}

export interface StepCount {
  playbook: string;
  ask: string;
  found: number;
}

export interface LootTotals {
  credentials: number;
  users: number;
  hashes: number;
  cracked: number;
  userFlags: number;
  rootFlags: number;
}

/** The Summary view (vault_summary): every box rolled up. Breakdowns keep a fixed order. */
export interface Summary {
  boxes: BoxRow[];
  broken: [string, string][];
  userOwned: number;
  rootOwned: number;
  retired: number;
  timeToUser: TimeStats;
  timeToRoot: TimeStats;
  byDifficulty: Count[];
  byOs: Count[];
  byPhase: Count[];
  techniques: TechniqueCount[];
  unusedTechniques: TechniqueRef[];
  playbooks: PlaybookTotal[];
  productiveSteps: StepCount[];
  services: Count[];
  loot: LootTotals;
  timeline: TimelineTally;
  independence: Independence;
}

/** One box's hint use (docs/features.md#independence-metric). */
export interface BoxIndependence {
  name: string;
  created: string | null;
  cold: number;
  hinted: number;
  hints: number;
}

/** Steps solved cold vs with hints; boxes oldest first. */
export interface Independence {
  cold: number;
  hinted: number;
  hints: number;
  boxes: BoxIndependence[];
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

/** Other tools' output, previewed before it's stored as evidence (docs/features.md#tool-output-as-evidence). */
export interface EvidencePreview {
  lines: number;
  bytes: number;
  /** The first lines, cleaned; shown as plain text only. */
  head: string;
  toolHint: string | null;
  suggestions: HostSuggestions;
}

/** Hostnames found in DNS records, offered with checkboxes. */
export interface HostSuggestions {
  /** Offered only when the box has no domain. */
  domain: string | null;
  hosts: string[];
}

/** What the user chose; Rust checks every field again. */
export interface EvidenceInput {
  tool: string;
  /** A service note path; null for the box note. */
  target: string | null;
  domain: string | null;
  hosts: string[];
}

export interface EvidenceResult {
  note: string;
  target: string;
  hostsAdded: number;
  domainSet: boolean;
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
  /** Hints revealed so far (all of them once the step is finished). */
  hints: string[];
  /** Rungs on the ladder: hints plus your command; 0 = no hints. */
  hintRungs: number;
  /** Rungs revealed while the step was todo. */
  hintsRevealed: number;
  /** Your command is the next locked rung; template and cmd are empty. */
  cmdHidden: boolean;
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
  /** What this box hasn't tried yet, box-wide (docs/features.md#coverage-panel). */
  coverage: Coverage;
}

/** A playbook step nobody has marked yet. */
export interface Untried {
  playbook: string;
  ask: string;
}

/** Steps in the playbooks that apply, and which are still todo. */
export interface Tally {
  playbooks: number;
  steps: number;
  untried: Untried[];
}

export interface ServiceCoverage {
  path: string;
  port: number;
  proto: string;
  service: string;
  /** `playbooks` is 0 when no playbook matches this service. */
  tally: Tally;
}

export interface PhaseCoverage {
  phase: Phase;
  current: boolean;
  /** An earlier phase with playbooks in which no step was marked. */
  skipped: boolean;
  tally: Tally;
}

export interface Coverage {
  services: ServiceCoverage[];
  /** Recon up to the box's current phase. */
  phases: PhaseCoverage[];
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

/** A line under "Playbook changes" in a box's retrospective (docs/features.md#lessons-into-playbooks). */
export interface Lesson {
  text: string;
  /** The playbook it's already in, as a step or a hint. */
  addedTo: string | null;
}

export interface TargetStep {
  id: string;
  ask: string;
  /** Room for one more hint. */
  canHint: boolean;
}

export interface Target {
  id: string;
  title: string;
  steps: TargetStep[];
}

export interface Lessons {
  retro: string | null;
  lessons: Lesson[];
  playbooks: Target[];
}

/** Recall drills (docs/features.md#recall-drills). */
export type Grade = 'again' | 'hard' | 'good' | 'easy';

export interface Field {
  label: string;
  text: string;
}

export interface Card {
  id: string;
  front: string;
  /** What to recall. */
  prompt: string;
  back: Field[];
  /** The note behind a technique card. */
  path: string | null;
  new: boolean;
}

export interface DeckInfo {
  id: string;
  title: string;
  total: number;
  due: number;
  new: number;
  /** Cards a session would show now (0: all caught up). */
  session: number;
}

export interface Drill {
  decks: DeckInfo[];
  /** Technique notes with nothing written yet. */
  unwritten: number;
  /** Reviewed cards due today or earlier, across decks. */
  due: number;
  /** Days in a row you drilled, and whether today is one of them. */
  streak: number;
  drilledToday: boolean;
}

export interface Graded {
  due: string;
  interval: number;
}

/** The findings lens (docs/features.md#findings). A finding in the box's findings.md. */
export interface ReportFinding {
  /** Its place in the file, for editing or deleting it. */
  index: number;
  title: string;
  severity: Severity | null;
  control: string;
  /** A technique note's name. */
  technique: string | null;
  /** Where it came from (`lead <time>`, `step <key>`). */
  source: string | null;
  evidence: string;
}

/** Something already recorded that could become a finding. */
export interface Suggestion {
  kind: 'technique' | 'lead' | 'step';
  title: string;
  severity: Severity | null;
  control: string;
  technique: string | null;
  source: string | null;
  evidence: string;
  context: string;
}

export interface Unmapped {
  path: string;
  title: string;
}

export interface BoxFindings {
  name: string;
  /** The box's findings.md. */
  path: string;
  findings: ReportFinding[];
  suggestions: Suggestion[];
  unmapped: Unmapped[];
  /** Technique names the box links to. */
  techniques: string[];
  /** The report as markdown, most severe first. */
  markdown: string;
}

/** What the Add/Edit finding form sends. */
export interface FindingInput {
  title: string;
  severity: Severity | null;
  control: string;
  technique: string | null;
  source: string | null;
  evidence: string;
}

/** One item of the getting-started checklist (docs/features.md#getting-started). */
export interface Check {
  id: string;
  label: string;
  hint: string;
  done: boolean;
}
