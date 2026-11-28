import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { load, mount } from '#tests/support/dom.mjs';

// jsdom has no blob URLs, so the test records what the hook makes and revokes.
const made = [];
const revoked = [];
URL.createObjectURL = (blob) => {
  const url = `blob:test/${made.length}`;
  made.push({ url, blob });
  return url;
};
URL.revokeObjectURL = (url) => revoked.push(url);

const { useObjectUrl } = await load('/src/hooks/use-object-url/index.ts');

function Preview({ blob }) {
  const url = useObjectUrl(blob);
  return h('output', null, url ?? 'none');
}

test('a blob gets one URL, revoked when the blob changes, cleared, or the preview unmounts', async () => {
  const first = new Blob(['<svg/>'], { type: 'image/svg+xml' });
  const second = new Blob(['png'], { type: 'image/png' });
  const view = await mount(h(Preview, { blob: first }));
  const shown = () => view.container.textContent;
  const firstUrl = made.find((entry) => entry.blob === first)?.url;
  assert.equal(shown(), firstUrl);

  await view.rerender(h(Preview, { blob: first }));
  assert.equal(made.filter((entry) => entry.blob === first).length, 1, 'same blob, same URL');

  await view.rerender(h(Preview, { blob: second }));
  const secondUrl = made.find((entry) => entry.blob === second)?.url;
  assert.equal(shown(), secondUrl);
  assert.ok(revoked.includes(firstUrl), 'the replaced URL is revoked');

  await view.rerender(h(Preview, { blob: null }));
  assert.equal(shown(), 'none');
  assert.ok(revoked.includes(secondUrl), 'clearing revokes the URL');

  await view.rerender(h(Preview, { blob: first }));
  const again = made.findLast((entry) => entry.blob === first)?.url;
  await view.unmount();
  assert.ok(revoked.includes(again), 'unmounting revokes the URL');
  assert.deepEqual(
    made.map((entry) => entry.url).filter((url) => !revoked.includes(url)),
    [],
    'every URL made was revoked',
  );
});
