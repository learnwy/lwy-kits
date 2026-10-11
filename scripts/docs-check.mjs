// Compares the committed API reference with a fresh TypeDoc render. TypeDoc stores its navigation
// and search data as deflate-compressed base64 (`window.navigationData = "…"`), whose bytes vary
// with the zlib of the Node that ran it; those payloads are compared after inflating, every
// other file byte for byte. Exits 1 and names each differing path.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { inflateSync } from 'node:zlib';

const [committed, fresh] = process.argv.slice(2);
if (!committed || !fresh) {
  console.error('usage: docs-check.mjs <committed-dir> <fresh-dir>');
  process.exit(2);
}

function files(root, dir = root) {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? files(root, path) : [relative(root, path)];
  });
}

const PAYLOAD = /^window\.(\w+) = "([A-Za-z0-9+/=]+)"\s*$/;

/** The comparable content: an inflated payload, or the raw bytes. */
function content(path) {
  const bytes = readFileSync(path);
  const match = PAYLOAD.exec(bytes.toString('utf8'));
  if (!match) return bytes;
  return Buffer.concat([Buffer.from(`${match[1]}=`), inflateSync(Buffer.from(match[2], 'base64'))]);
}

const left = new Set(files(committed));
const right = new Set(files(fresh));
const differing = [];
for (const path of new Set([...left, ...right])) {
  if (!left.has(path) || !right.has(path)) differing.push(`${path} (only in one tree)`);
  else if (!content(join(committed, path)).equals(content(join(fresh, path)))) differing.push(path);
}
if (differing.length > 0) {
  console.error(`docs/api is stale; run make docs:\n  ${differing.sort().join('\n  ')}`);
  process.exit(1);
}
