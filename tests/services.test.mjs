// The add-a-service catalog (docs/features.md#adding-a-service-by-hand): names are nmap's (so playbooks
// match), every starter playbook's service is pickable, and search behaves.
// Node runs the TypeScript module directly (type stripping).
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { KNOWN_SERVICES, parseCustom, searchServices } from '../src/lib/core/services.ts';

const root = join(import.meta.dirname, '..');

test('catalog names are already in the form Rust stores', () => {
  for (const k of KNOWN_SERVICES) {
    assert.match(k.name, /^[a-z0-9_-]{1,32}$/, k.name);
    assert.ok(k.port >= 1 && k.port <= 65535, `${k.name} port`);
  }
  const keys = KNOWN_SERVICES.map((k) => `${k.name}/${k.port}/${k.proto}`);
  assert.equal(new Set(keys).size, keys.length, 'no duplicate entries');
});

test("every starter playbook's service names can be picked", () => {
  const dir = join(root, 'src-tauri', 'resources', 'playbooks');
  const names = new Set(KNOWN_SERVICES.map((k) => k.name));
  for (const f of readdirSync(dir).filter((f) => f.endsWith('.md'))) {
    const m = readFileSync(join(dir, f), 'utf8').match(/^services:\s*\[([^\]]*)\]/m);
    for (const n of m ? m[1].split(',').map((x) => x.trim()).filter(Boolean) : []) {
      assert.ok(names.has(n), `${f}: ${n} is missing from KNOWN_SERVICES`);
    }
  }
});

test('search ranks exact name or port first, then prefixes, then the rest', () => {
  assert.equal(searchServices('').length, KNOWN_SERVICES.length);
  assert.equal(searchServices('ssh')[0].name, 'ssh');
  assert.equal(searchServices('445')[0].port, 445);
  assert.deepEqual(searchServices('database').map((k) => k.name), ['ms-sql-s', 'oracle-tns', 'mysql', 'postgresql', 'redis', 'mongodb']);
  assert.ok(searchServices('SMB').every((k) => /smb/i.test(`${k.name} ${k.label}`)));
  assert.equal(searchServices('udp snmp')[0].name, 'snmp', 'every word must match');
  assert.deepEqual(searchServices('zzz'), []);
});

test('a query with no match still gives a port and a name', () => {
  assert.deepEqual(parseCustom('8081'), { port: 8081, name: '' });
  assert.deepEqual(parseCustom('webmin 10000'), { port: 10000, name: 'webmin' });
  assert.deepEqual(parseCustom(' 99999 thing '), { port: null, name: '99999 thing' });
  assert.deepEqual(parseCustom('0'), { port: null, name: '0' });
});
