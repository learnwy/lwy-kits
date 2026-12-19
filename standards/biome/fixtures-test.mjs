#!/usr/bin/env node
// Biome rejection fixtures, driven by the fixtures themselves: every file under
// fixtures/rejected/biome*/ names what must reject it in a `rejects:` line among its first five
// lines, and this runner lints each file and holds it to exactly that.
//
//   // rejects: format                      the formatter
//   // rejects: lint/suspicious/noConsole   a Biome rule (its diagnostic category)
//   // rejects: plugin no-parent-import     a Grit plugin, by its file in biome/
//
// A rule or `format` runs with the shared configuration (biome/); a plugin runs with the
// fixture tree's adopter (`fixtures/<tree>-adopter/`, else `fixtures/biome-adopter/`). The file
// fails the gate when it is accepted, when a plugin fails to compile, when any diagnostic is not
// the named one (so a fixture proves only its own rule), and when it names nothing. A new
// fixture needs no Makefile line.
//
//   node biome/fixtures-test.mjs [<biome binary>]
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const biome = process.argv[2] ?? join(root, 'node_modules/.bin/biome');
const rejected = join(root, 'fixtures/rejected');
const EXPECT = /^\s*(?:\/\/|\/\*|#)\s*rejects:\s*(\S+)(?:\s+(\S+))?/;

function files(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? files(path) : [path];
  });
}

/** The messages a Grit plugin registers, read from its source. */
function pluginMessages(name) {
  const path = join(root, 'biome', `${name}.grit`);
  if (!existsSync(path)) return null;
  return [...readFileSync(path, 'utf8').matchAll(/message="((?:[^"\\]|\\.)*)"/g)].map(([, m]) =>
    m.replace(/\\(.)/g, '$1'),
  );
}

/** Biome's exit status, its JSON report (stdout), and everything it printed. */
function run(args) {
  try {
    const stdout = execFileSync(biome, args, { cwd: root, encoding: 'utf8', stdio: 'pipe' });
    return { status: 0, stdout, out: stdout };
  } catch (error) {
    const stdout = error.stdout ?? '';
    return { status: error.status ?? 1, stdout, out: `${stdout}${error.stderr ?? ''}` };
  }
}

function diagnostics(stdout) {
  try {
    return JSON.parse(stdout.slice(stdout.indexOf('{'))).diagnostics ?? [];
  } catch {
    return null;
  }
}

const failures = [];
let passed = 0;
// biome-parity holds configuration fixtures of biome/plugins-check.mjs, not lint fixtures.
const trees = readdirSync(rejected).filter(
  (name) => name.startsWith('biome') && name !== 'biome-parity',
);
for (const tree of trees) {
  for (const file of files(join(rejected, tree))) {
    const rel = relative(root, file);
    const head = readFileSync(file, 'utf8').split('\n').slice(0, 5);
    const match = head.map((line) => EXPECT.exec(line)).find(Boolean);
    if (!match) {
      failures.push(`${rel}: no \`rejects:\` line in its first five lines`);
      continue;
    }
    const [, kind, plugin] = match;
    const adopter = existsSync(join(root, 'fixtures', `${tree}-adopter`))
      ? `fixtures/${tree}-adopter`
      : 'fixtures/biome-adopter';
    const config = kind === 'plugin' ? adopter : 'biome';
    const command = kind === 'format' ? 'format' : 'lint';
    const { status, stdout, out } = run([command, '--reporter=json', '--error-on-warnings', '--config-path', config, rel]);
    if (/Failed to compile/.test(out)) {
      failures.push(`${rel}: a plugin failed to compile, so the fixture proves nothing`);
      continue;
    }
    if (status === 0) {
      failures.push(`${rel}: accepted, expected ${kind}${plugin ? ` ${plugin}` : ''}`);
      continue;
    }
    const found = diagnostics(stdout);
    if (found === null || found.length === 0) {
      failures.push(`${rel}: rejected without a readable diagnostic`);
      continue;
    }
    const messages = kind === 'plugin' ? pluginMessages(plugin ?? '') : null;
    if (kind === 'plugin' && messages === null) {
      failures.push(`${rel}: names plugin \`${plugin}\`, which is not a file in biome/`);
      continue;
    }
    const expected = (d) =>
      d.category === kind &&
      (kind !== 'plugin' || messages.some((m) => String(d.message).startsWith(m.slice(0, 60))));
    const other = found.filter((d) => !expected(d));
    if (other.length > 0) {
      failures.push(`${rel}: ${other.map((d) => d.category).join(', ')} besides or instead of ${kind}${plugin ? ` ${plugin}` : ''}`);
      continue;
    }
    passed += 1;
  }
}

for (const failure of failures) process.stderr.write(`FAIL ${failure}\n`);
if (passed + failures.length === 0) {
  process.stderr.write('biome fixtures: examined zero rejected fixtures\n');
  process.exit(1);
}
if (failures.length > 0) process.exit(1);
process.stdout.write(`biome fixtures: ${passed} rejected fixtures, each by exactly its named rule\n`);
