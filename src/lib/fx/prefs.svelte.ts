// Appearance and effects preferences. These are per-viewer UI choices, so they
// live in localStorage (never in the vault) and fall back to defaults when
// storage is unavailable.

export const THEMES = [
  { id: 'lime', label: 'Lime', accent: '#9fef00' },
  { id: 'teal', label: 'Teal', accent: '#2ee6c8' },
  { id: 'cobalt', label: 'Cobalt', accent: '#5b9dff' },
  { id: 'amber', label: 'Amber CRT', accent: '#ffb000' },
] as const;
export type ThemeId = (typeof THEMES)[number]['id'];

export interface FxPrefs {
  theme: ThemeId;
  /** Flag-capture animation and the PWNED stamp. */
  effects: boolean;
  /** Short terminal boot screen on start-up. */
  boot: boolean;
  /** Static scanline overlay (no animation). */
  scanlines: boolean;
  /** Play animations even when the OS asks for reduced motion (opt-in). */
  ignoreReducedMotion: boolean;
}

const KEY = 'fx';
const DEFAULTS: FxPrefs = { theme: 'lime', effects: true, boot: true, scanlines: false, ignoreReducedMotion: false };

function load(): FxPrefs {
  try {
    const raw = JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<FxPrefs>;
    return {
      theme: THEMES.some((t) => t.id === raw.theme) ? (raw.theme as ThemeId) : DEFAULTS.theme,
      effects: typeof raw.effects === 'boolean' ? raw.effects : DEFAULTS.effects,
      boot: typeof raw.boot === 'boolean' ? raw.boot : DEFAULTS.boot,
      scanlines: typeof raw.scanlines === 'boolean' ? raw.scanlines : DEFAULTS.scanlines,
      ignoreReducedMotion: raw.ignoreReducedMotion === true,
    };
  } catch {
    return { ...DEFAULTS };
  }
}

export const fx = $state<FxPrefs>(load());

const motionQuery = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-motion: reduce)') : null;
export const motion = $state({ reduced: motionQuery?.matches ?? false });
motionQuery?.addEventListener('change', (e) => (motion.reduced = e.matches));

/** Whether animation is allowed at all: the OS setting wins unless you opt out of it. */
export const motionOK = () => !motion.reduced || fx.ignoreReducedMotion;
/** Animated effects run only when enabled and motion is allowed. */
export const animate = () => fx.effects && motionOK();

function apply() {
  const root = document.documentElement;
  root.dataset.theme = fx.theme;
  root.classList.toggle('scanlines', fx.scanlines);
  root.classList.toggle('force-motion', fx.ignoreReducedMotion);
}

export function setFx(patch: Partial<FxPrefs>) {
  Object.assign(fx, patch);
  apply();
  try {
    localStorage.setItem(KEY, JSON.stringify(fx));
  } catch {
    /* not remembered, still applied */
  }
}

// Apply before the first paint (this module loads before App mounts).
apply();
