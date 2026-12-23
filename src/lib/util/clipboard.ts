// Strip control, zero-width and bidi characters before anything reaches the
// clipboard, so a copied command is exactly what you see (docs/security.md#safe-command-templating).
// eslint-disable-next-line no-control-regex
const UNSAFE = /[\u0000-\u0008\u000B-\u001F\u007F-\u009F\u200B-\u200F\u202A-\u202E\u2066-\u2069\uFEFF]/g;

export function sanitizeForCopy(text: string): string {
  return text.replace(UNSAFE, '');
}

export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(sanitizeForCopy(text));
    return true;
  } catch {
    return false;
  }
}
