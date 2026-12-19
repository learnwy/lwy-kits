import assert from 'node:assert/strict';
import { test } from 'node:test';
import { embeddedPath, parsePresentationHint, preferenceChoices } from '@learnwy/presentation';

const at = (path) => new URL(path, 'http://fixture.invalid');

test('embedding preserves the document query and fragment without duplicating the flag', () => {
  const url = at(embeddedPath('/canvas?theme=light&embedded=0#board'));
  assert.equal(url.pathname, '/canvas');
  assert.equal(url.searchParams.get('theme'), 'light');
  assert.deepEqual(url.searchParams.getAll('embedded'), ['1']);
  assert.deepEqual([...url.searchParams.keys()].sort(), ['embedded', 'theme']);
  assert.equal(url.hash, '#board');
});

test('the hint carries each set presentation value once and nothing else', () => {
  const url = at(
    embeddedPath('/app/?view=week&lang=fr#today', {
      mode: 'dark',
      palette: 'aurora',
      language: 'zh-CN',
    }),
  );
  assert.equal(url.pathname, '/app/');
  assert.deepEqual(
    [...url.searchParams],
    [
      ['view', 'week'],
      ['lang', 'zh-CN'],
      ['embedded', '1'],
      ['mode', 'dark'],
      ['palette', 'aurora'],
    ],
  );
  assert.equal(url.hash, '#today');
  assert.deepEqual(
    [...at(embeddedPath('/svc', { palette: 'nebula' })).searchParams],
    [
      ['embedded', '1'],
      ['palette', 'nebula'],
    ],
  );
  assert.deepEqual(
    [...at(embeddedPath('/svc', { mode: 'system', language: 'system' })).searchParams],
    [
      ['embedded', '1'],
      ['mode', 'system'],
      ['lang', 'system'],
    ],
  );
});

test('the builder rejects values outside the shared vocabulary', () => {
  const url = at(
    embeddedPath('/svc', {
      mode: 'sepia',
      palette: '__proto__',
      language: 'zh-Hans',
      token: 'secret',
    }),
  );
  assert.deepEqual([...url.searchParams], [['embedded', '1']]);
});

test('builder and receiver round-trip every vocabulary value', () => {
  for (const mode of preferenceChoices.mode) {
    for (const palette of preferenceChoices.palette) {
      for (const language of preferenceChoices.language) {
        const presentation = { mode, palette, language };
        assert.deepEqual(
          parsePresentationHint(at(embeddedPath('/svc#x', presentation)).search),
          presentation,
        );
      }
    }
  }
});
