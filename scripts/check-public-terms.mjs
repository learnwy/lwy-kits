// scripts/check-public-terms.mjs: tracked-file red-line gate for the public kit.
// Zero dependencies (Node built-ins + `git ls-files -z`). Tokens are fragments joined at
// runtime so this source holds no complete banned literal; exits 1 on hits, 2 on read/git failure.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const join = (value) => value.split('|').join('');
// Semicolon separates tokens; `|` splits each token into fragments so this source holds no
// complete banned literal. One long string literal is left as-is by the formatter.
const LEXICON =
  'byt|ed;byt|edance;tik|tok;dou|yin;awe|me;lar|k;lar|ksuite;fei|shu;mee|go;slar|dar;li|bra;kep|ler;bot|mux;dev|box;super|-relay;ku|ka;corp|link;lyn|x;can|teen;wang|yang';
const TERMS = LEXICON.split(';').map(join);
const SEP = '\0';
// The frozen generator-owned icon tables keep one public icon token (red-line preservation):
// exact path+term pairs only, never a whole-file blanket or any other term/path.
const ICON_TOKEN = join('can|teen');
const EXEMPT = new Set([
  `packages/ui/src/components/icon/icons.ts${SEP}${ICON_TOKEN}`,
  `packages/ui/src/components/icon/glyphs.ts${SEP}${ICON_TOKEN}`,
  `packages/host/tests/fixtures/daemon-wire.json${SEP}${ICON_TOKEN}`,
]);
const excluded = (path) =>
  path === 'LICENSE' || path === 'pnpm-lock.yaml' || path.startsWith('docs/api/');

function trackedFiles() {
  try {
    return execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8' })
      .split(SEP)
      .filter(Boolean)
      .sort();
  } catch (error) {
    console.error(`public-terms: git ls-files failed: ${error.message}`);
    process.exit(2);
  }
}
const files = trackedFiles();

// Case-insensitive match bounded by non-letter/digit neighbours: a longer ordinary word with a
// token as prefix is not a hit; standalone/hyphenated/underscored uses are. One per term/line.
function termsOnLine(line) {
  const lower = line.toLowerCase();
  const edge = (ch) => ch === undefined || !/[A-Za-z0-9]/.test(ch);
  return TERMS.filter((term) => {
    const needle = term.toLowerCase();
    let from = 0;
    for (;;) {
      const at = lower.indexOf(needle, from);
      if (at === -1) return false;
      if (edge(line[at - 1]) && edge(line[at + needle.length])) return true;
      from = at + 1;
    }
  });
}
const hits = [];
const readErrors = [];
for (const file of files) {
  if (excluded(file)) continue;
  let bytes;
  try {
    bytes = readFileSync(file);
  } catch (error) {
    readErrors.push(`${file}: ${error.code ?? error.message}`);
    continue;
  }
  if (bytes.includes(0)) continue; // skip binary assets
  bytes
    .toString('utf8')
    .split(/\r?\n/)
    .forEach((line, index) => {
      for (const term of termsOnLine(line)) {
        const key = `${file}${SEP}${term}`;
        if (!EXEMPT.has(key)) hits.push(`${file}:${index + 1}: ${term}`);
      }
    });
}
for (const hit of hits) process.stdout.write(`${hit}\n`);
if (readErrors.length > 0) {
  for (const error of readErrors) console.error(`public-terms: cannot read ${error}`);
  process.exit(2);
}
process.exit(hits.length > 0 ? 1 : 0);
