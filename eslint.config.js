// Lint rules for the frontend, tests and isolation script (`npm run lint`).
// Types are checked by svelte-check, and Rust imports by
// tests/layers.test.mjs. When a bug earns a rule (AGENTS.md#when-you-fix-a-bug),
// its message says what to do instead and why.
import js from '@eslint/js';
import svelte from 'eslint-plugin-svelte';
import ts from 'typescript-eslint';
import svelteConfig from './svelte.config.js';

// The UI's layers, lowest first (docs/development.md#layers). Each folder in
// src/lib/ may import from the ones before it.
const LAYERS = ['core', 'api', 'util', 'state', 'components'];

const tauri = {
  group: ['@tauri-apps/*'],
  message: 'Only src/lib/api/ talks to Rust. Add a typed call there, so every command stays in one reviewed list.',
};
const parent = {
  group: ['../*'],
  message: 'Import across folders with $lib/..., so the layer rules can see it; use ./ within a folder.',
};

/** What files in one layer may not import. */
function layer(name, i) {
  const above = LAYERS.slice(i + 1);
  const patterns = [parent];
  if (name !== 'api') patterns.push(tauri);
  if (above.length) {
    patterns.push({
      group: above.flatMap((l) => [`$lib/${l}`, `$lib/${l}/*`, `$lib/${l}/**`]),
      message: `src/lib/${name}/ may only import from the layers below it (docs/development.md#layers). Move the shared part down, or pass it in from above.`,
    });
  }
  return {
    files: [`src/lib/${name}/**/*.{ts,svelte}`],
    rules: { 'no-restricted-imports': ['error', { patterns }] },
  };
}

export default ts.config(
  { ignores: ['dist/', 'src-tauri/', '.claude/'] },
  js.configs.recommended,
  ts.configs.recommended,
  svelte.configs.recommended,
  {
    files: ['**/*.svelte', '**/*.svelte.ts'],
    languageOptions: { parserOptions: { parser: ts.parser, extraFileExtensions: ['.svelte'], svelteConfig } },
  },
  {
    // TypeScript already reports unknown names, and knows the browser's.
    files: ['src/**/*.{ts,svelte}', 'vite.config.ts'],
    rules: { 'no-undef': 'off' },
  },
  { files: ['isolation/*.js'], languageOptions: { sourceType: 'script', globals: { window: 'readonly' } } },
  { files: ['src/App.svelte', 'src/main.ts'], rules: { 'no-restricted-imports': ['error', { patterns: [tauri] }] } },
  ...LAYERS.map(layer),
);
