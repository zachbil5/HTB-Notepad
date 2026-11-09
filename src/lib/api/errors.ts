// Turning a failed call into a message for the status bar or a dialog.
export function errorMessage(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
