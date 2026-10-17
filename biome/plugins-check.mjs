#!/usr/bin/env node
// Biome plugin parity: every product web root enables the shared plugins in
// biome/required-plugins.txt, and every plugin path a configuration lists resolves to a file.
//
// A root configuration (`"root"` absent or true) must list each required plugin, at its top level
// or in any override. A nested configuration (`"root": false`, `"extends": "//"`) inherits the
// root's plugins, so only its own plugin paths are checked: Biome resolves them against the file
// that lists them, and a path that names no file would leave the rule inert. The repository that
// owns what a plugin points adopters to (the UI kit, for no-raw-controls) is exempted by name in
// the list: `exempt <plugin> <package.json name> <reason>`. Passing zero files,
// or no root configuration, fails: a gate that examined nothing proves nothing.
//
//   node biome/plugins-check.mjs <biome.json | biome.jsonc>...
import { existsSync, readFileSync } from 'node:fs';
import { basename, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));

/** The JSONC text as JSON: comments outside strings and trailing commas removed. */
function stripJsonc(text) {
  let out = '';
  let inString = false;
  for (let at = 0; at < text.length; at += 1) {
    const c = text[at];
    if (inString) {
      out += c;
      if (c === '\\') {
        out += text[at + 1] ?? '';
        at += 1;
      } else if (c === '"') {
        inString = false;
      }
    } else if (c === '"') {
      inString = true;
      out += c;
    } else if (c === '/' && text[at + 1] === '/') {
      while (at < text.length && text[at] !== '\n') at += 1;
      out += '\n';
    } else if (c === '/' && text[at + 1] === '*') {
      const end = text.indexOf('*/', at + 2);
      at = end === -1 ? text.length : end + 1;
    } else {
      out += c;
    }
  }
  return out.replace(/,(\s*[}\]])/g, '$1');
}

/**
 * The required plugin names, and the owner exemptions: `exempt <plugin> <package> <reason>`
 * lets the web root whose sibling package.json is named `<package>` leave `<plugin>` off (the
 * repository that owns what the plugin points adopters to). An exemption without a reason, or
 * for a plugin the list does not require, is itself a problem.
 */
function required(path) {
  const names = [];
  const exemptions = [];
  const problems = [];
  const lines = readFileSync(path, 'utf8')
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '' && !line.startsWith('#'));
  for (const line of lines) {
    const [word, plugin, owner, ...reason] = line.split(/\s+/);
    if (word !== 'exempt') {
      names.push(line);
    } else if (!plugin || !owner || reason.length === 0) {
      problems.push(`${path}: "${line}" needs exempt <plugin> <package> <reason>`);
    } else {
      exemptions.push({ plugin, owner, line });
    }
  }
  for (const { plugin, line } of exemptions) {
    if (!names.includes(plugin)) {
      problems.push(`${path}: "${line}" exempts a plugin the list does not require`);
    }
  }
  return { names, exemptions, problems };
}

/** The `name` of the package.json beside `file`, or undefined when there is none. */
function packageName(file) {
  try {
    return JSON.parse(readFileSync(resolve(dirname(file), 'package.json'), 'utf8')).name;
  } catch {
    return undefined;
  }
}

/** Problems with one configuration file, and whether it is a root. */
function check(file, { names, exemptions }) {
  const problems = [];
  let config;
  try {
    config = JSON.parse(stripJsonc(readFileSync(file, 'utf8')));
  } catch (error) {
    return { root: false, problems: [`${file}: cannot read as JSONC (${error.message})`] };
  }
  const plugins = [
    ...(config.plugins ?? []),
    ...(config.overrides ?? []).flatMap((override) => override.plugins ?? []),
  ];
  for (const plugin of plugins) {
    if (!existsSync(resolve(dirname(file), plugin))) {
      problems.push(`${file}: plugin path ${plugin} names no file, so the rule is inert`);
    }
  }
  const root = config.root !== false;
  if (root) {
    const enabled = new Set(plugins.map((plugin) => basename(plugin, '.grit')));
    const owner = packageName(file);
    const exempt = new Set(
      exemptions.filter((entry) => entry.owner === owner).map((entry) => entry.plugin),
    );
    for (const name of names) {
      if (!enabled.has(name) && !exempt.has(name)) {
        problems.push(`${file}: the required plugin ${name}.grit is not enabled`);
      }
    }
  }
  return { root, problems };
}

const argv = process.argv.slice(2);
// `--list <file>` reads another list (the fixture test's malformed exemptions).
const listAt = argv[0] === '--list' ? argv[1] : resolve(here, 'required-plugins.txt');
const files = argv[0] === '--list' ? argv.slice(2) : argv;
if (files.length === 0 || !listAt) {
  process.stderr.write(
    'usage: node biome/plugins-check.mjs [--list <required-plugins.txt>] <biome.json | biome.jsonc>...\n',
  );
  process.exit(2);
}
const list = required(listAt);
let roots = 0;
const problems = [...list.problems];
for (const file of files) {
  const result = check(file, list);
  if (result.root) roots += 1;
  problems.push(...result.problems);
}
if (roots === 0) {
  problems.push(`examined zero root configurations among: ${files.join(' ')}`);
}
if (problems.length > 0) {
  process.stderr.write(`${problems.join('\n')}\n`);
  process.stderr.write(
    '  enable each plugin of lwy-standards biome/required-plugins.txt in the web root\n',
  );
  process.exit(1);
}
process.stdout.write(
  `biome plugin parity: ${files.length} configurations, ${roots} roots enable every required plugin\n`,
);
