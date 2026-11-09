// Per-viewer UI preferences in localStorage; never vault data. Storage can
// be unavailable, in which case the default is used and nothing is saved.

export function readFlag(key: string, fallback: boolean): boolean {
  try {
    const v = localStorage.getItem(key);
    return v === null ? fallback : v === '1';
  } catch {
    return fallback;
  }
}

export function writeFlag(key: string, value: boolean) {
  try {
    localStorage.setItem(key, value ? '1' : '0');
  } catch {
    /* storage unavailable: the preference just isn't remembered */
  }
}
