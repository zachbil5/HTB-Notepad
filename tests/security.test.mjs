// Frontend security checks (docs/security.md#webview-hardening), run with `npm test` (node:test,
// no extra dependencies).
//
// 1. The isolation hook really refuses anything that isn't one of the app's
//    own commands: it's executed here with fake IPC payloads.
// 2. Nothing in src/ renders raw HTML or evaluates strings as code, so the
//    "no XSS sink" rule is enforced rather than just observed.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import vm from 'node:vm';

const root = join(import.meta.dirname, '..');

function loadIsolationHook() {
  const window = {};
  vm.runInNewContext(readFileSync(join(root, 'isolation', 'index.js'), 'utf8'), { window });
  assert.equal(typeof window.__TAURI_ISOLATION_HOOK__, 'function', 'hook installed');
  return window.__TAURI_ISOLATION_HOOK__;
}

test('isolation hook passes the app commands through', () => {
  const hook = loadIsolationHook();
  for (const cmd of ['read_note', 'write_note', 'search', 'export_save']) {
    const payload = { cmd, callback: 1, error: 2, payload: {} };
    assert.equal(hook(payload), payload, cmd);
  }
});

test('isolation hook refuses plugin, core and unknown commands', () => {
  const hook = loadIsolationHook();
  const hostile = [
    'plugin:opener|open_url',
    'plugin:opener|open_path',
    'plugin:dialog|open',
    'plugin:fs|read_text_file',
    'plugin:shell|execute',
    'plugin:event|emit',
    'plugin:webview|create_webview_window',
    'plugin:window|set_title',
    'read_note ',
    'READ_NOTE',
    '__proto__',
    'constructor',
    '',
  ];
  for (const cmd of hostile) {
    assert.throws(() => hook({ cmd, callback: 1, error: 2, payload: {} }), /blocked IPC command/, JSON.stringify(cmd));
  }
  for (const payload of [null, undefined, {}, { cmd: 42 }, { cmd: ['read_note'] }, 'read_note']) {
    assert.throws(() => hook(payload), /blocked IPC command/, JSON.stringify(payload));
  }
});

function sourceFiles(dir) {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sourceFiles(path);
    return /\.(svelte|ts|js|mjs)$/.test(name) ? [path] : [];
  });
}

test('no raw HTML or string evaluation in the frontend', () => {
  const sinks = [
    [/\{@html\b/, '{@html} renders raw HTML'],
    [/\.(innerHTML|outerHTML)\s*=/, 'innerHTML/outerHTML assignment'],
    [/\binsertAdjacentHTML\s*\(/, 'insertAdjacentHTML'],
    [/\bdocument\.write\s*\(/, 'document.write'],
    [/(^|[^.\w])eval\s*\(/, 'eval'],
    [/\bnew\s+Function\s*\(/, 'new Function'],
    [/\bset(Timeout|Interval)\s*\(\s*['"`]/, 'string passed to setTimeout/setInterval'],
  ];
  const found = [];
  for (const file of sourceFiles(join(root, 'src'))) {
    readFileSync(file, 'utf8')
      .split('\n')
      .forEach((line, i) => {
        if (/^\s*(\/\/|\*)/.test(line)) return; // comments
        for (const [re, what] of sinks) {
          if (re.test(line)) found.push(`${relative(root, file)}:${i + 1}: ${what}`);
        }
      });
  }
  assert.deepEqual(found, [], `XSS/eval sinks found:\n${found.join('\n')}`);
});
