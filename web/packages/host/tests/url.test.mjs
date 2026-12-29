import assert from 'node:assert/strict';
import test from 'node:test';
import { endpointPath, withQuery } from '@learnwy/host';

test('withQuery serializes scalars, arrays, special characters, and omits empty optionals', () => {
  assert.equal(
    withQuery('/api/items', {
      q: 'a&b=c?d#e',
      limit: 20,
      active: true,
      empty: '',
      missing: undefined,
      nil: null,
      tag: ['alpha', undefined, 'beta/1'],
    }),
    '/api/items?q=a%26b%3Dc%3Fd%23e&limit=20&active=true&tag=alpha&tag=beta%2F1',
  );
  assert.equal(withQuery('/api/items', { empty: '', nil: null, missing: undefined }), '/api/items');
  assert.equal(withQuery('/api/items'), '/api/items');
});

test('withQuery preserves existing query parameters, URLSearchParams, and #fragments', () => {
  assert.equal(
    withQuery('/ai-usage?tab=guard#details', { key: 'pkg/skill&v=1', boundary: 'self' }),
    '/ai-usage?tab=guard&key=pkg%2Fskill%26v%3D1&boundary=self#details',
  );
  const params = new URLSearchParams({ mode: 'dark', lang: 'en' });
  assert.equal(withQuery('/workbench#top', params), '/workbench?mode=dark&lang=en#top');
  assert.equal(withQuery('/workbench#top', new URLSearchParams()), '/workbench#top');
});

test('endpointPath URI-encodes every named route parameter', () => {
  assert.equal(
    endpointPath('/api/lore/:boundary/entries/:entry_id', {
      boundary: 'self',
      entry_id: 'note/a?b#c',
    }),
    '/api/lore/self/entries/note%2Fa%3Fb%23c',
  );
});
