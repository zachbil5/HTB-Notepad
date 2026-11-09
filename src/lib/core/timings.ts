// UI timings in one place (milliseconds). Effect animations keep their own
// timings next to their keyframes in src/lib/components/fx/.

/** Quiet time after the last keystroke before a note is saved. */
export const AUTOSAVE_MS = 600;
/** How long a status-bar message stays. */
export const FLASH_MS = 2200;
/** How long a "copied" confirmation shows on a button or chip. */
export const COPIED_MS = 1200;
/** Inbox folder check interval, while the window is visible and an inbox is set. */
export const INBOX_POLL_MS = 5000;
/** Pause in typing before the palette runs a full-text search. */
export const SEARCH_DEBOUNCE_MS = 120;
