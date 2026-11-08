// Typed wrappers around the Rust commands. The frontend has no direct
// filesystem access: every vault operation goes through these.
import { invoke } from '@tauri-apps/api/core';

export type Entry =
  | { kind: 'dir'; name: string; path: string; children: Entry[] }
  | { kind: 'file'; name: string; path: string };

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
  closeWindow: () => invoke<void>('close_window'),
};

export function errorMessage(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
