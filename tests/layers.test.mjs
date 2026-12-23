// Rust imports point one way (docs/development.md#layers): pure core, then
// vault, then features, then commands. Run with `npm test`. The UI's layers
// are in eslint.config.js. Not here: imports inside a module's own folder.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { basename, join } from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';

const src = join(import.meta.dirname, '..', 'src-tauri', 'src');

/** Lowest first. A module may import from its own layer or a lower one. */
const LAYERS = [
  // Pure: no vault and no app.
  ['clock', 'error', 'frontmatter', 'lines', 'markdown', 'references', 'scan', 'startup', 'template', 'text', 'validate'],
  ['vault'],
  [
    'boxes', 'config', 'drills', 'entries', 'evidence', 'export', 'findings', 'getting_started', 'inbox',
    'index', 'loot', 'playbook', 'services', 'starter', 'summary', 'usage',
  ],
  ['commands'],
];

/** lib.rs wires everything together, and the tests may look anywhere. */
const UNLAYERED = ['lib', 'main', 'ipc_surface_tests'];

/** Imports that break the rules today. Fix one and delete it; don't add any. */
const KNOWN = [
  'validate -> vault', // vault's file name rule, which is pure and could move down
  'boxes -> services', // a box's view lists its services
  'boxes -> playbook', // the /etc/hosts command reads the profile's variables
  'boxes -> starter', // built-in templates, while starter needs BOXES_DIR
];

const modules = readdirSync(src).filter((f) => f.endsWith('.rs')).map((f) => basename(f, '.rs'));

/** The code without comments and the inline test module at its end. */
function code(path) {
  const text = readFileSync(path, 'utf8').replace(/\/\/.*$/gm, '');
  const tests = text.search(/^#\[cfg\(test\)\]\s*\nmod \w+ \{/m);
  return tests < 0 ? text : text.slice(0, tests);
}

/** The crate's modules named in `text`, as `crate::x` or `crate::{x, y::Z}`. */
function crateModules(text) {
  const found = new Set();
  for (const m of text.matchAll(/\bcrate::(\w+)/g)) found.add(m[1]);
  for (const m of text.matchAll(/\bcrate::\{/g)) {
    let depth = 1;
    let top = '';
    for (let i = m.index + m[0].length; i < text.length && depth > 0; i++) {
      if (text[i] === '{') depth++;
      else if (text[i] === '}') depth--;
      else if (depth === 1) top += text[i];
    }
    for (const item of top.split(',')) {
      const name = /^\s*(\w+)/.exec(item)?.[1];
      if (name) found.add(name);
    }
  }
  return [...found].filter((name) => modules.includes(name));
}

function imports(module) {
  const files = [join(src, `${module}.rs`)];
  const folder = join(src, module);
  if (existsSync(folder)) {
    for (const f of readdirSync(folder, { recursive: true })) {
      if (f.endsWith('.rs') && !/tests\.rs$/.test(f)) files.push(join(folder, f));
    }
  }
  return new Set(files.flatMap((f) => crateModules(code(f))).filter((m) => m !== module));
}

const layered = modules.filter((m) => !UNLAYERED.includes(m));
const layerOf = (m) => LAYERS.findIndex((names) => names.includes(m));
const edges = layered.flatMap((from) => [...imports(from)].map((to) => ({ from, to, name: `${from} -> ${to}` })));

test('every Rust module has a layer', () => {
  assert.deepEqual(layered.filter((m) => layerOf(m) < 0), [], 'Add the module to LAYERS in tests/layers.test.mjs');
  assert.deepEqual(LAYERS.flat().filter((m) => !modules.includes(m)), [], 'LAYERS names a module that is gone');
  assert.ok(edges.length > 60, `found only ${edges.length} imports, so the pattern no longer matches them`);
});

test('Rust modules import only from their own layer or a lower one', () => {
  const upward = edges.filter((e) => layerOf(e.to) > layerOf(e.from) && !KNOWN.includes(e.name)).map((e) => e.name);
  assert.deepEqual(upward, [], 'A lower layer imports a higher one. Move the shared part down, or pass it in as an argument.');
});

test('Rust modules do not import each other in a circle', () => {
  const next = (m) => edges.filter((e) => e.from === m && !KNOWN.includes(e.name)).map((e) => e.to);
  const done = new Set();
  const cycles = [];
  const visit = (m, path) => {
    if (path.includes(m)) return void cycles.push([...path.slice(path.indexOf(m)), m].join(' -> '));
    if (done.has(m)) return;
    for (const to of next(m)) visit(to, [...path, m]);
    done.add(m);
  };
  layered.forEach((m) => visit(m, []));
  assert.deepEqual(cycles, [], 'Break the circle: move what both need into a lower module, or pass it in as an argument.');
});

test('known exceptions still exist', () => {
  const names = edges.map((e) => e.name);
  assert.deepEqual(KNOWN.filter((k) => !names.includes(k)), [], 'Fixed: delete it from KNOWN so it stays fixed');
});
