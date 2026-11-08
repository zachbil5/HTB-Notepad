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
  closeWindow: () => invoke<void>('close_window'),
};

export function errorMessage(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
