import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { act, click, load, mount, wait } from './support/dom.mjs';

// The kit's read and value views: ResourceStatus over each state of a `useResource` read,
// CopyButton reporting each clipboard outcome, and Truncate keeping the full text accessible.
const { ResourceStatus } = await load('/src/components/resource-status/index.ts');
const { CopyButton } = await load('/src/components/copy-button/index.ts');
const { Truncate } = await load('/src/components/truncate/index.ts');

/** A read in the given state; `refetch` counts its calls. */
function resource(state) {
  const read = {
    data: null,
    stale: false,
    error: null,
    failure: null,
    loading: false,
    refetches: 0,
    ...state,
  };
  read.refetch = () => {
    read.refetches += 1;
  };
  return read;
}

const list = (data) =>
  h(
    'ul',
    null,
    data.map((item) => h('li', { key: item }, item)),
  );

test('a first read in flight shows a loading status and no data', async () => {
  const view = await mount(h(ResourceStatus, { resource: resource({ loading: true }) }, list));
  assert.equal(view.container.querySelector('[role="status"]').textContent, 'Loading…');
  assert.equal(view.container.querySelector('ul'), null);
  await view.unmount();
});

test('a failed read is an alert with its sentence, and Retry refetches', async () => {
  const read = resource({
    error: 'Request failed (409): The current state does not allow this action.',
  });
  const view = await mount(h(ResourceStatus, { resource: read }, list));
  const alert = view.container.querySelector('[role="alert"]');
  assert.match(alert.textContent, /Request failed \(409\)/);
  await click(alert.querySelector('button'));
  assert.equal(read.refetches, 1);
  await view.unmount();
});

test('earlier data stays shown and is marked out of date; a failed refetch adds the alert', async () => {
  const view = await mount(
    h(ResourceStatus, { resource: resource({ data: ['a'], stale: true, loading: true }) }, list),
  );
  assert.equal(view.container.querySelector('li').textContent, 'a');
  assert.equal(view.container.querySelector('[data-stale]').textContent, 'May be out of date');
  assert.equal(view.container.querySelector('[role="alert"]'), null);
  await view.rerender(
    h(
      ResourceStatus,
      { resource: resource({ data: ['a'], stale: true, error: 'Unable to connect.' }) },
      list,
    ),
  );
  assert.ok(view.container.querySelector('[role="alert"]'));
  assert.equal(view.container.querySelector('li').textContent, 'a');
  await view.unmount();
});

test('fill passes the height on to the data, and a failed refetch still adds the alert', async () => {
  const read = resource({ data: ['a'], stale: true, error: 'Unable to connect.' });
  const view = await mount(h(ResourceStatus, { resource: read, fill: true }, list));
  const column = view.container.querySelector('ul').parentElement;
  // The chain a pane needs to scroll on its own: a flex column that grows and may shrink.
  for (const name of ['flex', 'flex-col', 'flex-1', 'min-h-0']) {
    assert.ok(column.classList.contains(name), name);
  }
  const alert = column.querySelector('[role="alert"]');
  assert.match(alert.textContent, /Unable to connect/);
  await click(alert.querySelector('button'));
  assert.equal(read.refetches, 1);
  assert.equal(view.container.querySelector('li').textContent, 'a');
  await view.unmount();
});

test('an empty answer shows the empty view; fresh data shows no marker or alert', async () => {
  const empty = await mount(
    h(ResourceStatus, { resource: resource({ data: [] }), empty: h('p', { id: 'none' }) }, list),
  );
  assert.ok(empty.container.querySelector('#none'));
  assert.equal(empty.container.querySelector('ul'), null);
  await empty.unmount();

  const custom = await mount(
    h(
      ResourceStatus,
      { resource: resource({ data: { items: [] } }), isEmpty: (data) => data.items.length === 0 },
      () => h('p', { id: 'data' }),
    ),
  );
  assert.equal(custom.container.textContent, 'Nothing here yet.');
  await custom.unmount();

  const fresh = await mount(h(ResourceStatus, { resource: resource({ data: ['b'] }) }, list));
  assert.equal(fresh.container.querySelector('li').textContent, 'b');
  assert.equal(fresh.container.querySelector('[data-stale]'), null);
  assert.equal(fresh.container.querySelector('[role="alert"]'), null);
  await fresh.unmount();
});

/** Replaces the browser clipboard for one test (`undefined` removes it). */
function setClipboard(clipboard) {
  Object.defineProperty(navigator, 'clipboard', { value: clipboard, configurable: true });
}

test('CopyButton reports copied, denied, and unsupported, in its label and a status', async () => {
  const cases = [
    [{ writeText: async () => {} }, 'copied', 'Copied'],
    [{ writeText: async () => Promise.reject(new Error('no')) }, 'denied', 'Copy failed'],
    [undefined, 'unsupported', 'Copy unavailable'],
  ];
  for (const [clipboard, outcome, label] of cases) {
    setClipboard(clipboard);
    const seen = [];
    const view = await mount(
      h(CopyButton, { text: () => 'abc', host: null, onOutcome: (o) => seen.push(o) }),
    );
    const button = view.container.querySelector('button');
    assert.equal(button.textContent, 'Copy');
    await click(button);
    await act(() => wait(0));
    assert.deepEqual(seen, [outcome]);
    assert.equal(button.textContent, label);
    assert.equal(view.container.querySelector('[role="status"]').textContent, label);
    await view.unmount();
  }
  setClipboard(undefined);
});

test('Truncate keeps the whole text in the DOM and the title, named once', async () => {
  const text = 'web/packages/console/src/features/a-very-long-path/with-many-segments.tsx';
  const view = await mount(h(Truncate, { text, mono: true }));
  const span = view.container.querySelector('span');
  assert.equal(span.textContent, text);
  assert.equal(span.title, text);
  assert.equal(span.getAttribute('aria-label'), null, 'the text itself is the name');
  assert.match(span.className, /truncate/);
  await view.unmount();
});
