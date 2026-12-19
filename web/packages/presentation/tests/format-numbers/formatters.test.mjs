import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  between,
  clockText,
  colorText,
  durationParts,
  hashSeed,
  hexToRgb,
  mixHex,
  mulberry32,
  nextSeed,
  parseHex,
  pick,
  randomFromSeed,
  readableText,
  relativeLuminance,
  rgbToHex,
  toTsv,
  trimNumber,
  uniform,
} from '@learnwy/presentation';

const take = (random, count) => Array.from({ length: count }, random);

test('toTsv writes a header and rows, and a tab or line break cannot split a cell', () => {
  assert.equal(
    toTsv(
      ['Class', 'n = 10'],
      [
        ['O(1)', '1'],
        ['O(n)\tlinear', 'line\r\none'],
      ],
    ),
    'Class\tn = 10\nO(1)\t1\nO(n) linear\tline one',
  );
  assert.equal(toTsv(['Only'], []), 'Only');
});

test('clockText reads m:ss below an hour and h:mm:ss from one', () => {
  assert.equal(clockText(0), '0:00');
  assert.equal(clockText(65_000), '1:05');
  assert.equal(clockText(3_723_000), '1:02:03');
  assert.equal(clockText(-5), '0:00');
  assert.equal(clockText(Number.NaN), '0:00');
});

test('clockText rounds a partial second down for a stopwatch and up for a countdown', () => {
  assert.equal(clockText(59_001), '0:59');
  assert.equal(clockText(59_001, 'up'), '1:00');
  assert.equal(clockText(1, 'up'), '0:01');
});

test('durationParts drops zero parts and picks the precision by size', () => {
  assert.deepEqual(durationParts(2592), [
    { unit: 'min', value: 43 },
    { unit: 's', value: 12 },
  ]);
  assert.deepEqual(durationParts(31_536 + 0.4), [
    { unit: 'h', value: 8 },
    { unit: 'min', value: 45 },
    { unit: 's', value: 36 },
  ]);
  assert.deepEqual(durationParts(0.8643), [{ unit: 'ms', value: 864.3 }]);
  assert.deepEqual(durationParts(90_061), [
    { unit: 'd', value: 1 },
    { unit: 'h', value: 1 },
    { unit: 'min', value: 1 },
    { unit: 's', value: 1 },
  ]);
  assert.deepEqual(durationParts(0), [{ unit: 's', value: 0 }]);
});

test('durationParts rounds at unit edges without a zero or carried-over part', () => {
  assert.deepEqual(durationParts(0.99996), [{ unit: 's', value: 1 }]);
  assert.deepEqual(durationParts(0.00004), [{ unit: 'ms', value: 0 }]);
  assert.deepEqual(durationParts(3600.4), [{ unit: 'h', value: 1 }]);
  assert.deepEqual(durationParts(8.64), [{ unit: 's', value: 8.6 }]);
  assert.deepEqual(durationParts(3 * 86400 + 60), [
    { unit: 'd', value: 3 },
    { unit: 'min', value: 1 },
  ]);
});

test('durationParts has no parts for a duration that never ends or is negative', () => {
  assert.deepEqual(durationParts(Number.POSITIVE_INFINITY), []);
  assert.deepEqual(durationParts(-1), []);
});

test('the same seed yields the same sequence, and different seeds differ', () => {
  assert.deepEqual(take(randomFromSeed('lwy'), 20), take(randomFromSeed('lwy'), 20));
  assert.deepEqual(take(mulberry32(42), 5), take(mulberry32(42), 5));
  assert.notDeepEqual(take(randomFromSeed('a'), 5), take(randomFromSeed('b'), 5));
  assert.notEqual(hashSeed('ab'), hashSeed('ba'));
});

test('hashSeed is FNV-1a over UTF-8 bytes (published vectors)', () => {
  assert.equal(hashSeed(''), 0x811c9dc5);
  assert.equal(hashSeed('a'), 0xe40c292c);
  assert.equal(hashSeed('foobar'), 0xbf9cf968);
  // Two-byte UTF-8 (é = C3 A9) hashes its bytes, not its code unit.
  const bytes = [0xc3, 0xa9].reduce(
    (hash, byte) => Math.imul(hash ^ byte, 0x01000193) >>> 0,
    0x811c9dc5,
  );
  assert.equal(hashSeed('é'), bytes);
});

test('seeded values stay in their ranges and spread over them', () => {
  const values = take(randomFromSeed('spread'), 5000);
  assert.ok(values.every((value) => value >= 0 && value < 1));
  const mean = values.reduce((sum, value) => sum + value, 0) / values.length;
  assert.ok(Math.abs(mean - 0.5) < 0.02, `mean ${mean}`);
  const random = randomFromSeed('bounds');
  const ints = new Set();
  for (let i = 0; i < 2000; i += 1) {
    const value = uniform(random, 100, 300);
    assert.ok(value >= 100 && value < 300);
    ints.add(between(random, 1, 3));
  }
  assert.deepEqual([...ints].sort(), [1, 2, 3]);
  assert.ok(['x', 'y'].includes(pick(random, ['x', 'y'])));
});

test('nextSeed is derived, different, and stable', () => {
  assert.equal(nextSeed('lwy'), nextSeed('lwy'));
  assert.notEqual(nextSeed('lwy'), 'lwy');
  assert.match(nextSeed('lwy'), /^[0-9a-z]{6}$/);
});

test('parseHex accepts short and long forms and rejects the rest', () => {
  assert.equal(parseHex('#F80'), '#ff8800');
  assert.equal(parseHex('  1A2b3C '), '#1a2b3c');
  for (const text of ['', '#', '#12', '#1234', '#12345678', 'red', '#ggg']) {
    assert.equal(parseHex(text), null, text);
  }
});

test('hex channels round-trip, clamp, and mix', () => {
  assert.deepEqual(hexToRgb('#ff8000'), { r: 255, g: 128, b: 0 });
  assert.equal(rgbToHex({ r: 300, g: -4, b: 127.6 }), '#ff0080');
  assert.equal(mixHex('#000000', '#ff0080', 0.5), '#800040');
  assert.equal(mixHex('#000000', '#ffffff', 1), '#ffffff');
});

test('luminance picks the readable text colour', () => {
  assert.equal(relativeLuminance('#000000'), 0);
  assert.equal(relativeLuminance('#ffffff'), 1);
  assert.equal(readableText('#e0e5ec'), 'dark');
  assert.equal(readableText('#1f2937'), 'light');
});

test('colorText keeps an opaque hex and writes rgba() for translucency', () => {
  assert.equal(colorText('#336699', 1.4), '#336699');
  assert.equal(colorText('#336699', 0.12345), 'rgba(51, 102, 153, 0.123)');
  assert.equal(trimNumber(-0.001), '0');
  assert.equal(trimNumber(12.5), '12.5');
});
