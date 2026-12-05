// App-wide UI state: which dialog is open, status-bar messages and the side
// panel. No vault data lives here.
import { errorMessage, type FindingInput, type LogKind } from '$lib/api';
import { readFlag, readText, writeFlag, writeText } from './storage';
import { FLASH_MS } from '$lib/core/timings';

export type Dialog =
  | 'new-box'
  | 'edit-box'
  | 'delete-box'
  | 'delete-entry'
  | 'box-info'
  | 'log'
  | 'import'
  | 'add-service'
  | 'palette'
  | 'export'
  | 'settings'
  | 'shortcuts';

/** What fills the main pane. */
export type MainView = 'note' | 'summary' | 'drill' | 'findings';

/** What the delete dialog is about (its wording depends on it). */
export type DeleteKind = 'box' | 'note' | 'folder';

export class Ui {
  dialog = $state<Dialog | null>(null);
  /** Sticky error in the status bar, until dismissed. */
  error = $state<string | null>(null);
  /** Short confirmation in the status bar. */
  flash = $state<string | null>(null);
  /** Playbook guide / backlinks panel (remembered per computer). */
  sideOpen = $state(readFlag('guideOpen', true));
  /** Starting text for the quick log (e.g. from a playbook step marked found). */
  logInitial = $state<{ kind: LogKind; text: string } | undefined>();

  /** The note or folder the delete-entry dialog asks about. */
  deleteTarget = $state<{ path: string; kind: DeleteKind } | null>(null);

  /** What fills the main pane: the open note, the Summary or Drill view,
   *  or the open box's Findings (opening any note goes back to 'note'). */
  view = $state<MainView>('note');
  /** The side panel's tab (guide, coverage, lessons, links), remembered. */
  sideTab = $state(readText('side-tab', 'guide'));
  /** A finding to open the Findings view's form with (from a found step). */
  findingDraft = $state<FindingInput | null>(null);
  /** The box the box-info dialog shows. */
  infoBox = $state<string | null>(null);

  #flashTimer: ReturnType<typeof setTimeout> | undefined;

  open(dialog: Dialog) {
    this.dialog = dialog;
  }

  close() {
    this.dialog = null;
  }

  /** Ask before deleting a note or folder. */
  confirmDelete(path: string, kind: DeleteKind) {
    this.deleteTarget = { path, kind };
    this.dialog = 'delete-entry';
  }

  showFlash(message: string) {
    this.flash = message;
    clearTimeout(this.#flashTimer);
    this.#flashTimer = setTimeout(() => (this.flash = null), FLASH_MS);
  }

  /** Show an error from a failed call in the status bar. */
  fail(e: unknown) {
    this.error = errorMessage(e);
  }

  selectSideTab(id: string) {
    this.sideTab = id;
    writeText('side-tab', id);
  }

  toggleSide() {
    this.sideOpen = !this.sideOpen;
    writeFlag('guideOpen', this.sideOpen);
  }
}
