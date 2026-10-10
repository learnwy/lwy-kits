import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parsePresentationHint, preferenceChoices, resolveLocale } from '@lwy/presentation';

test('the receiver reads only embedded documents and ignores unknown values individually', () => {
  assert.equal(parsePresentationHint('?mode=dark&palette=tide'), null);
  assert.equal(parsePresentationHint('?embedded=true&mode=dark'), null);
  assert.deepEqual(parsePresentationHint('?embedded=1'), {});
  assert.deepEqual(
    parsePresentationHint('?embedded=1&mode=dusk&palette=plum&lang=fr&layout=focus&token=x'),
    { palette: 'plum' },
  );
  assert.deepEqual(parsePresentationHint('embedded=1&mode=light&lang=en'), {
    mode: 'light',
    language: 'en',
  });
});

test('the vocabulary is the closed set every host and receiver validates against', () => {
  assert.deepEqual(preferenceChoices, {
    mode: ['system', 'light', 'dark'],
    palette: ['cobalt', 'tide', 'slate', 'plum'],
    layout: ['workspace', 'focus'],
    language: ['system', 'en', 'zh-CN'],
  });
  for (const language of preferenceChoices.language) {
    assert.deepEqual(parsePresentationHint(`?embedded=1&lang=${language}`), { language });
  }
});

test('a system language resolves against the platform language', () => {
  assert.equal(resolveLocale('system', 'zh-Hans-CN'), 'zh-CN');
  assert.equal(resolveLocale('system', 'zh'), 'zh-CN');
  assert.equal(resolveLocale('system', 'zhx'), 'en');
  assert.equal(resolveLocale('zh-CN', 'en-US'), 'zh-CN');
});
