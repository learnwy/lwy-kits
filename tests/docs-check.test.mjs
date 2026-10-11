import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { deflateSync } from 'node:zlib';

// scripts/docs-check.mjs compares TypeDoc's compressed payloads by content, so a different zlib
// on another Node passes while a real change still fails.
const script = fileURLToPath(new URL('../scripts/docs-check.mjs', import.meta.url));
const root = mkdtempSync(join(tmpdir(), 'lwy-docs-check-'));
after(() => rmSync(root, { recursive: true, force: true }));

function tree(name, navigation, page = '<html>page</html>') {
  const dir = join(root, name);
  mkdirSync(join(dir, 'assets'), { recursive: true });
  writeFileSync(join(dir, 'index.html'), page);
  writeFileSync(join(dir, 'assets', 'navigation.js'), navigation);
  return dir;
}

const payload = (json, level) =>
  `window.navigationData = "${deflateSync(Buffer.from(json), { level }).toString('base64')}"\n`;
const check = (a, b) => spawnSync(process.execPath, [script, a, b], { encoding: 'utf8' });

test('payloads compressed differently but equal in content pass', () => {
  const json = JSON.stringify([{ text: 'Select', path: 'functions/ui.Select.html' }]);
  const a = tree('a', payload(json, 9));
  const b = tree('b', payload(json, 1));
  assert.notEqual(payload(json, 9), payload(json, 1), 'the fixture bytes really differ');
  assert.equal(check(a, b).status, 0);
});

test('a changed payload, page, or file set fails and names the path', () => {
  const a = tree('c', payload('["Select"]', 9));
  const changedPayload = check(a, tree('d', payload('["Switch"]', 9)));
  assert.equal(changedPayload.status, 1);
  assert.match(changedPayload.stderr, /assets\/navigation\.js/);

  const changedPage = check(a, tree('e', payload('["Select"]', 9), '<html>other</html>'));
  assert.equal(changedPage.status, 1);
  assert.match(changedPage.stderr, /index\.html/);

  const extra = tree('f', payload('["Select"]', 9));
  writeFileSync(join(extra, 'new.html'), 'x');
  const changedSet = check(a, extra);
  assert.equal(changedSet.status, 1);
  assert.match(changedSet.stderr, /new\.html \(only in one tree\)/);
});
