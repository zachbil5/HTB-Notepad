// The docs stay true to the repo: links and section references resolve, and
// the feature map lists files that exist and leaves none out. Run with
// `npm test`. Not here: whether the prose is right.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, posix } from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';

const root = join(import.meta.dirname, '..');
const read = (path) => readFileSync(join(root, path), 'utf8');
/** Tracked files, plus new ones git doesn't ignore yet. */
const files = execFileSync('git', ['ls-files', '-z', '--cached', '--others', '--exclude-standard'], { cwd: root, encoding: 'utf8' })
  .split('\0')
  .filter((f) => f && existsSync(join(root, f)));
// Finished reviews describe the repo as it was, so they aren't checked.
const docs = files.filter((f) => /^(docs\/(?!reviews\/).*|[^/]+)\.md$/.test(f));

/** The document without its code blocks, whose "#" lines aren't headings. */
function prose(text) {
  let fence = null;
  return text
    .split('\n')
    .filter((line) => {
      const mark = /^\s*(`{3,})/.exec(line)?.[1];
      if (fence) {
        if (mark && mark.length >= fence.length && line.trim() === mark) fence = null;
        return false;
      }
      if (mark) fence = mark;
      return !mark;
    })
    .join('\n');
}

/** GitHub's anchors for a document's headings. */
function anchors(path) {
  return new Set(
    [...prose(read(path)).matchAll(/^#{1,6} (.+)$/gm)].map(([, h]) =>
      h.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').trim().replace(/\s/g, '-'),
    ),
  );
}

/** Why `path#anchor` doesn't resolve, or null when it does. */
function broken(path, anchor) {
  if (!existsSync(join(root, path))) return `${path} doesn't exist`;
  if (anchor && !anchors(path).has(anchor)) return `${path} has no heading for #${anchor}`;
  return null;
}

test('links between docs resolve', () => {
  const problems = [];
  for (const doc of docs) {
    for (const [, target] of prose(read(doc)).matchAll(/\]\(([^)\s]+)\)/g)) {
      if (/^[a-z]+:/.test(target)) continue; // a web address
      const [path, anchor] = target.split('#');
      const why = broken(path ? posix.join(posix.dirname(doc), path) : doc, anchor);
      if (why) problems.push(`${doc}: ${why}`);
    }
  }
  assert.deepEqual(problems, [], `Fix the link, or the heading it names:\n${problems.join('\n')}`);
});

test('doc sections named in code and config exist', () => {
  const problems = [];
  let seen = 0;
  for (const file of files.filter((f) => /\.(rs|ts|js|mjs|svelte|css|toml|yml)$/.test(f) && f !== 'tests/docs.test.mjs')) {
    const text = read(file);
    for (const [, path, anchor] of text.matchAll(/\b((?:docs\/[\w/-]+|[A-Z]+)\.md)#([\w-]+)/g)) {
      seen++;
      const why = broken(path, anchor);
      if (why) problems.push(`${file}: ${why}`);
    }
    if (/§\d/.test(text)) problems.push(`${file}: names a section by number; use docs/<file>.md#<heading>`);
  }
  assert.ok(seen > 50, `found only ${seen} references, so the pattern no longer matches them`);
  assert.deepEqual(problems, [], `Point the comment at the section that explains it now:\n${problems.join('\n')}`);
});

/** Every file or folder the feature map names, as a path from the root. */
function mapped() {
  const [features, shared] = read('docs/feature-map.md').split('## Shared by every feature');
  const rows = (text) => text.split('\n').filter((l) => l.startsWith('| ')).map((l) => l.split('|').slice(1, -1));
  const code = (cell) => [...cell.matchAll(/`([^`]+)`/g)].map((m) => m[1]);
  const [header, ...body] = rows(features);
  const bases = header.map((cell) => code(cell)[0] ?? '');
  // Column 0 is the feature's name and column 1 its docs, checked as links.
  const paths = body.flatMap((row) => row.flatMap((cell, i) => (i < 2 ? [] : code(cell).map((p) => bases[i] + p))));
  assert.ok(paths.length > 50, `read only ${paths.length} paths from the feature table`);
  return [...paths, ...rows(shared).flatMap((row) => code(row[1]))];
}

test('the feature map names only files and folders that exist', () => {
  const missing = mapped().filter((p) => !existsSync(join(root, p)) || p.endsWith('/') !== statSync(join(root, p)).isDirectory());
  assert.deepEqual(missing, [], `docs/feature-map.md names paths that are gone (folders end in "/"):\n${missing.join('\n')}`);
});

test('the feature map leaves nothing out', () => {
  const map = mapped();
  const listed = (file) => map.some((p) => p === file || (p.endsWith('/') && file.startsWith(p)));
  const mustList = files.filter(
    (f) =>
      /^src-tauri\/src\/[^/]+\.rs$/.test(f) ||
      (dirname(f) === 'src-tauri/src/commands' && !f.endsWith('/tests.rs')) ||
      /^src\/lib\/(state|components)\//.test(f),
  );
  assert.ok(mustList.length > 80, `matched only ${mustList.length} files`);
  const unlisted = mustList.filter((f) => !listed(f));
  assert.deepEqual(unlisted, [], `Add these to their feature's row in docs/feature-map.md:\n${unlisted.join('\n')}`);
});
