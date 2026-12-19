import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  delimiterAligns,
  markdownCell,
  renderMarkdownTable,
  splitTableRow,
} from '@learnwy/presentation';

test('a cell escapes backslashes and pipes, and keeps or joins line breaks', () => {
  assert.equal(markdownCell('a|b\\c'), 'a\\|b\\\\c');
  assert.equal(markdownCell('one\r\ntwo\rthree\nfour'), 'one<br>two<br>three<br>four');
  assert.equal(markdownCell('  one \n\n two  ', { lineBreak: 'space' }), 'one two');
  // An escaped cell reads back as one cell with its pipe.
  assert.deepEqual(splitTableRow(`| ${markdownCell('x | y')} | z |`), ['x \\| y', 'z']);
});

test('rows split at unescaped pipes, with the outer pipes optional', () => {
  assert.deepEqual(splitTableRow('| a | b |'), ['a', 'b']);
  assert.deepEqual(splitTableRow('a|b'), ['a', 'b']);
  assert.deepEqual(splitTableRow('| a \\| b | `c` |'), ['a \\| b', '`c`']);
  assert.deepEqual(splitTableRow('|  |x|'), ['', 'x']);
  assert.deepEqual(splitTableRow('| a \\|'), ['a \\|']);
});

test('delimiter rows give each column its alignment', () => {
  assert.deepEqual(delimiterAligns('|:--|:-:|--:|---|'), ['left', 'center', 'right', 'none']);
  assert.equal(delimiterAligns('| a | b |'), null);
  assert.equal(delimiterAligns('|:-:x|'), null);
  assert.equal(delimiterAligns('| : |'), null);
});

test('a table pads every column to its widest cell on the side its alignment leaves open', () => {
  const rows = [
    ['Name', 'Qty', 'Note'],
    ['apple', '3', 'ok'],
    ['kiwi', '12'],
  ];
  assert.deepEqual(renderMarkdownTable(rows, ['left', 'right', 'center']), [
    '| Name  | Qty | Note |',
    '| :---- | --: | :--: |',
    '| apple |   3 |  ok  |',
    '| kiwi  |  12 |      |',
  ]);
});

test('wide characters take two columns, combining marks none', () => {
  const lines = renderMarkdownTable(
    [
      ['a', 'b'],
      ['\u{4e2d}\u{6587}', 'e\u{301}'],
    ],
    ['none', 'none'],
  );
  assert.deepEqual(lines, [
    '| a    | b   |',
    '| ---- | --- |',
    '| \u{4e2d}\u{6587} | e\u{301}   |',
  ]);
});

test('cells beyond the aligned columns are kept, and an indent prefixes every line', () => {
  assert.deepEqual(renderMarkdownTable([['a'], ['1', '2']], ['none'], { indent: '  ' }), [
    '  | a   |',
    '  | --- |',
    '  | 1   | 2 |',
  ]);
});

test('rendering what was read back is unchanged (idempotent)', () => {
  const lines = renderMarkdownTable(
    [
      ['h1', 'h2'],
      ['x', 'yy'],
    ],
    ['left', 'right'],
  );
  const aligns = delimiterAligns(lines[1]);
  const rows = [lines[0], ...lines.slice(2)].map(splitTableRow);
  assert.deepEqual(renderMarkdownTable(rows, aligns ?? []), lines);
});
