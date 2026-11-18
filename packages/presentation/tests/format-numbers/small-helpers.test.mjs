// Row ids, type guards, CSV text, and CSS length factors. The CSV cases were the web app's
// (`utilities-csv.test.mjs`) and loan-calc's, copied here when the writer moved into the kit.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  CSS_PX_PER_INCH,
  CSS_PX_PER_UNIT,
  csvField,
  isPlainObject,
  nextFreeId,
  nextFreeIndex,
  toCsv,
} from '@learnwy/presentation';

test('a free id skips the ones taken, starting after their count', () => {
  assert.equal(nextFreeId('h', []), 'h1');
  assert.equal(nextFreeId('h', ['h1', 'h2']), 'h3');
  // Two rows: 3 is tried first; it is taken, so 4.
  assert.equal(nextFreeId('h', ['h1', 'h3']), 'h4');
  assert.equal(nextFreeId('h', ['h2']), 'h3');
  assert.equal(nextFreeId('h', ['h5']), 'h2');
  assert.equal(nextFreeIndex('o', new Set(['o1', 'o2', 'o3'])), 4);
  assert.equal(nextFreeIndex('o', ['x1']), 2);
  assert.equal(nextFreeId('e', new Set(['e5', 'e6']), { from: 5 }), 'e7');
  assert.equal(
    nextFreeId(
      's',
      (function* () {
        yield 's1';
        yield 's2';
      })(),
    ),
    's3',
  );
});

test('a plain object is an object with fields, not null or an array', () => {
  assert.equal(isPlainObject({}), true);
  assert.equal(isPlainObject({ a: 1 }), true);
  assert.equal(isPlainObject(JSON.parse('{"version":1}')), true);
  for (const value of [null, undefined, [], [1], 'x', 3, true]) {
    assert.equal(isPlainObject(value), false, String(value));
  }
});

test('a CSV field is quoted only when it must be', () => {
  assert.equal(csvField(' padded ', ','), ' padded ');
  assert.equal(csvField('a,b', ';'), 'a,b');
  assert.equal(csvField('a,b'), '"a,b"');
  assert.equal(csvField('say "hi"', ','), '"say ""hi"""');
  assert.equal(csvField('cr\ronly', ','), '"cr\ronly"');
  assert.equal(csvField('two\nlines'), '"two\nlines"');
});

test('CSV rows end in CRLF by default, and keep a row of one empty field', () => {
  assert.equal(
    toCsv([
      ['Month', 'Payment, total'],
      ['1', '1234.05'],
    ]),
    'Month,"Payment, total"\r\n1,1234.05\r\n',
  );
  assert.equal(toCsv([['h'], [''], ['x']], { lineEnding: '\n' }), 'h\n""\nx\n');
  assert.equal(toCsv([['a', 'b']], { delimiter: '\t', lineEnding: '\r\n' }), 'a\tb\r\n');
  assert.equal(toCsv([[]]), '""\r\n');
  assert.equal(toCsv([]), '');
});

test('CSS absolute units are fixed multiples of the 96 px inch', () => {
  assert.equal(CSS_PX_PER_INCH, 96);
  assert.equal(CSS_PX_PER_UNIT.px, 1);
  assert.equal(CSS_PX_PER_UNIT.in, 96);
  assert.equal(CSS_PX_PER_UNIT.pc, 16);
  assert.equal(CSS_PX_PER_UNIT.pt, 4 / 3);
  assert.ok(Math.abs(CSS_PX_PER_UNIT.cm * 2.54 - 96) < 1e-12);
  assert.ok(Math.abs(CSS_PX_PER_UNIT.mm * 25.4 - 96) < 1e-12);
  assert.ok(Math.abs(CSS_PX_PER_UNIT.Q * 4 - CSS_PX_PER_UNIT.mm) < 1e-12);
});
