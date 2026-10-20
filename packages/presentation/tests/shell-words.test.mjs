import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import { quoteShellWord, shellCommandLine, splitShellWords } from '@learnwy/presentation';

/** The words `sh` itself splits the line into, printed one per line by printf. */
function posixWords(line) {
  const run = spawnSync('/bin/sh', ['-c', `printf '%s\\n' ${line}`], { encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  return run.stdout.split('\n').slice(0, -1);
}

const words = (text) => {
  const result = splitShellWords(text);
  assert.equal(result.ok, true, JSON.stringify(result));
  return result.ok ? result.words : [];
};

test('ordinary command words stay bare', () => {
  for (const word of [
    'git',
    '--soft',
    'HEAD~1',
    'origin/main',
    '--set-upstream-to=origin/x',
    '-u',
  ]) {
    assert.equal(quoteShellWord(word), word);
  }
});

test('words a shell would expand or split are single-quoted, a leading = and ~ among them', () => {
  assert.equal(quoteShellWord('fix the login bug'), "'fix the login bug'");
  assert.equal(quoteShellWord('HEAD^'), "'HEAD^'");
  assert.equal(quoteShellWord('~/notes'), "'~/notes'");
  assert.equal(quoteShellWord('stash@{2}'), "'stash@{2}'");
  assert.equal(quoteShellWord('$HOME'), "'$HOME'");
  assert.equal(quoteShellWord('=ls'), "'=ls'");
  assert.equal(quoteShellWord('https://x.dev/a?b'), "'https://x.dev/a?b'");
  assert.equal(quoteShellWord(''), "''");
});

test('an embedded single quote closes, escapes, and reopens the quoting', () => {
  assert.equal(quoteShellWord("don't"), "'don'\\''t'");
});

test('the shell splits a built line back into exactly the original words', () => {
  const original = [
    "it's done!",
    'a  b',
    'tab\there',
    '*.log',
    '$(rm -rf /)',
    '`x`',
    'semi;colon',
    'back\\slash',
    'HEAD~2',
    '',
  ];
  assert.deepEqual(posixWords(shellCommandLine(original)), original);
  assert.deepEqual(words(shellCommandLine(original)), original);
});

test('single quotes keep everything literally, including backslashes and $', () => {
  assert.deepEqual(words(`curl 'a\\b $HOME "x"'`), ['curl', 'a\\b $HOME "x"']);
});

test("the '\\'' idiom closes, escapes, and reopens a single quote", () => {
  assert.deepEqual(words(`echo 'it'\\''s'`), ['echo', "it's"]);
});

test('double quotes unescape only $ ` " \\ and newline', () => {
  assert.deepEqual(words(`x "a \\"b\\" \\$c \\n \\\\"`), ['x', 'a "b" $c \\n \\']);
});

test("ANSI-C $'…' decodes escapes as Chrome's Copy as cURL writes them", () => {
  assert.deepEqual(words(`--data-raw $'{"a":"x\\ny"}\\u00e9\\x41\\'q'`), [
    '--data-raw',
    '{"a":"x\ny"}\u{e9}A\'q',
  ]);
  assert.deepEqual(words(`$'\\101\\U0001F600'`), ['A\u{1f600}']);
});

test('an ANSI-C code point beyond Unicode stays literal instead of failing', () => {
  assert.deepEqual(words(`$'\\UFFFFFFFF'`), ['\\UFFFFFFFF']);
});

test('backslash-newline continues the line; adjacent quoted parts join into one word', () => {
  assert.deepEqual(words('curl \\\n  -H \'A: \'"b"c \\\r\n -k'), ['curl', '-H', 'A: bc', '-k']);
});

test('an empty quoted word is still a word; a # mid-word is not a comment', () => {
  assert.deepEqual(words(`a '' b#c # trailing comment`), ['a', '', 'b#c']);
  assert.deepEqual(words('   '), []);
});

test('unclosed quotes report their kind and offset', () => {
  assert.deepEqual(splitShellWords(`curl 'abc`), { ok: false, code: 'unclosed-single', offset: 5 });
  assert.deepEqual(splitShellWords(`curl "abc`), { ok: false, code: 'unclosed-double', offset: 5 });
  assert.deepEqual(splitShellWords(`curl $'abc`), { ok: false, code: 'unclosed-ansi', offset: 5 });
});

test('quoting round-trips through splitting', () => {
  for (const word of ["it's", '', 'a b', '$x', 'plain-word_1.txt', '"q"', 'new\nline', '=x', '~']) {
    assert.deepEqual(words(quoteShellWord(word)), [word]);
  }
});
