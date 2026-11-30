// The closed sets of values a box can take, with their UI labels. This is
// the single frontend source: types in api.ts and every select, stepper and
// picker derive from it. The ids must match the Rust enums in
// src-tauri/src/boxes.rs (checked by the `schema_matches_frontend` test).

export const PHASES = [
  { id: 'recon', label: 'Recon' },
  { id: 'enum', label: 'Enum' },
  // A milestone is ticked after the phase it closes.
  { id: 'foothold', label: 'Foothold', milestone: { id: 'user', label: 'User' } },
  { id: 'privesc', label: 'PrivEsc', milestone: { id: 'root', label: 'Root' } },
  { id: 'retro', label: 'Retro' },
] as const;

export const OSES = [
  { id: 'linux', label: 'Linux' },
  { id: 'windows', label: 'Windows' },
  { id: 'other', label: 'Other' },
] as const;

export const DIFFICULTIES = [
  { id: 'easy', label: 'Easy' },
  { id: 'medium', label: 'Medium' },
  { id: 'hard', label: 'Hard' },
  { id: 'insane', label: 'Insane' },
  { id: 'unknown', label: 'Unknown' },
] as const;

export const PROFILES = [
  { id: 'parrot', label: 'Parrot OS' },
  { id: 'kali', label: 'Kali' },
] as const;

export const LOG_KINDS = [
  { id: 'note', label: 'Note', hint: 'Anything worth remembering' },
  { id: 'lead', label: 'Lead', hint: 'A clue worth following: something that moves you forward' },
  { id: 'dead-end', label: 'Dead end', hint: "Tried it, didn't work, and why" },
  { id: 'command', label: 'Command', hint: 'A command you ran (stored as a bash block)' },
  { id: 'output', label: 'Output', hint: 'Pasted tool output (stored as a code block, escape codes stripped)' },
] as const;

/** How serious a finding is, most severe first (findings.rs). */
export const SEVERITIES = [
  { id: 'critical', label: 'Critical' },
  { id: 'high', label: 'High' },
  { id: 'medium', label: 'Medium' },
  { id: 'low', label: 'Low' },
  { id: 'info', label: 'Info' },
] as const;

export type Phase = (typeof PHASES)[number]['id'];
export type Milestone = NonNullable<Extract<(typeof PHASES)[number], { milestone: object }>['milestone']>['id'];
export type Os = (typeof OSES)[number]['id'];
export type Difficulty = (typeof DIFFICULTIES)[number]['id'];
export type Profile = (typeof PROFILES)[number]['id'];
export type LogKind = (typeof LOG_KINDS)[number]['id'];
export type Severity = (typeof SEVERITIES)[number]['id'];

/** Defaults for a new box. */
export const DEFAULTS = { os: 'linux', difficulty: 'easy', profile: 'parrot' } as const satisfies {
  os: Os;
  difficulty: Difficulty;
  profile: Profile;
};
