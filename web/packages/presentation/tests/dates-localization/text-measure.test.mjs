import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  displayWidth,
  graphemes,
  textPosition,
  textSizes,
  utf8Length,
} from '@learnwy/presentation';

test('sizes count code points, graphemes, UTF-16 units, and UTF-8 bytes', () => {
  assert.deepEqual(textSizes('e\u{301}\u{1f44d}'), {
    codePoints: 3,
    graphemes: 2,
    utf16: 4,
    utf8: 7,
  });
  assert.deepEqual(textSizes(''), { codePoints: 0, graphemes: 0, utf16: 0, utf8: 0 });
});

test('UTF-8 length matches the platform encoder at each length boundary', () => {
  const encoder = new TextEncoder();
  for (const codePoint of [0x41, 0x7f, 0x80, 0x7ff, 0x800, 0xffff, 0x10000, 0x1f600, 0x10ffff]) {
    const char = String.fromCodePoint(codePoint);
    assert.equal(utf8Length(char), encoder.encode(char).length, codePoint.toString(16));
  }
  // A lone surrogate is written as U+FFFD, three bytes, as the encoder writes it.
  assert.equal(utf8Length('\u{d800}x'), encoder.encode('\u{d800}x').length);
});

test('graphemes keep a flag, a family emoji, and a combining sequence whole', () => {
  assert.deepEqual(graphemes('\u{1f1e8}\u{1f1f3}e\u{301}'), ['\u{1f1e8}\u{1f1f3}', 'e\u{301}']);
  const family = '\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}';
  assert.deepEqual(graphemes(`a${family}`), ['a', family]);
});

test('display width: wide characters and emoji take two columns, marks none', () => {
  assert.equal(displayWidth('\u{4e2d}\u{6587}'), 4);
  assert.equal(displayWidth('e\u{301}'), 1);
  assert.equal(displayWidth('\u{1f44d}\u{1f3fd}'), 2);
  assert.equal(displayWidth('ab\u{200b}c'), 3);
  assert.equal(displayWidth('\u{ff21}'), 2);
});

test('positions count lines across LF, CRLF, and CR', () => {
  assert.deepEqual(textPosition('abc', 0), { line: 1, column: 1 });
  assert.deepEqual(textPosition('abc', 2), { line: 1, column: 3 });
  assert.deepEqual(textPosition('a\nbc', 3), { line: 2, column: 2 });
  assert.deepEqual(textPosition('a\r\nbc', 4), { line: 2, column: 2 });
  assert.deepEqual(textPosition('a\rb\r\n\nc', 6), { line: 4, column: 1 });
});

test('position columns count code points, so an emoji is one column', () => {
  assert.deepEqual(textPosition('\u{1f600}\u{1f600}x', 4), { line: 1, column: 3 });
  assert.deepEqual(textPosition('\u{d800}x', 1), { line: 1, column: 2 });
  // An offset between CR and LF starts the next line; past the end clamps.
  assert.deepEqual(textPosition('a\r\nb', 2), { line: 2, column: 1 });
  assert.deepEqual(textPosition('abc', 99), { line: 1, column: 4 });
});
