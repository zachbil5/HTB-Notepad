// The shortcut table (docs/features.md#keyboard-shortcuts) is what both the key handler and the
// "?" sheet read: every app action has a key, and no key does two things.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SHORTCUTS, shortcutHandler } from '../src/lib/components/app/shortcuts.ts';

const ACTIONS = ['newNote', 'newFolder', 'openVault', 'newBox', 'log', 'importScan', 'toggleSide', 'palette', 'settings'];

test('every app action has a shortcut, and no combination is used twice', () => {
  for (const a of ACTIONS) assert.ok(SHORTCUTS.some((s) => s.action === a), `${a} has no shortcut`);
  const combos = SHORTCUTS.flatMap((s) => (s.match ?? []).map((m) => `${m.key}${m.shift ? '+shift' : ''}`));
  assert.equal(new Set(combos).size, combos.length, `duplicate: ${combos}`);
  for (const s of SHORTCUTS) assert.ok(s.keys && s.label, 'every row has keys and a label');
});

test('the handler runs what the table says, and only with Ctrl or Cmd', () => {
  const ran = [];
  const actions = Object.fromEntries(ACTIONS.map((a) => [a, () => ran.push(a)]));
  const handle = shortcutHandler(() => true, actions);
  const key = (k, o = {}) => handle({ key: k, ctrlKey: true, metaKey: false, altKey: false, shiftKey: false, preventDefault() {}, stopPropagation() {}, ...o });
  key('k');
  key('P');
  key('B', { shiftKey: true });
  key('b'); // Ctrl+B alone does nothing
  key('l', { ctrlKey: false }); // no modifier
  key('n', { shiftKey: true });
  key('i', { metaKey: true, ctrlKey: false });
  assert.deepEqual(ran, ['palette', 'palette', 'newBox', 'newFolder', 'importScan']);
  const off = shortcutHandler(() => false, actions);
  off({ key: 'k', ctrlKey: true, altKey: false, shiftKey: false, preventDefault() {}, stopPropagation() {} });
  assert.equal(ran.length, 5, 'disabled while a dialog is open');
});
