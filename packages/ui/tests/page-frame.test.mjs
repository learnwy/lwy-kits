import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';

// The page rule in one place: tabs only with two or more sections, the selected tab in
// `?tab=`, and the title row left to a host that already shows it. Runs in a jsdom window with
// a real URL so the default adapter can write history.
const dom = new JSDOM('<!doctype html><body></body>', {
  url: 'http://localhost/page',
  pretendToBeVisual: true,
});
for (const name of [
  'window',
  'document',
  'navigator',
  'HTMLElement',
  'Node',
  'KeyboardEvent',
  'Event',
]) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../', import.meta.url)),
});
after(() => loader.close());
const { PageFrame } = await loader.load('/src/components/page-frame/page-frame.tsx');

const section = (id, label = id.toUpperCase()) => ({
  id,
  label,
  render: () => createElement('p', { 'data-section': id }, `${label} content`),
});
const three = [section('summary'), section('events'), section('performance')];

/** An in-memory adapter recording every write, standing in for a router's search params. */
function memorySearch(query = '') {
  const writes = [];
  const adapter = {
    params: new URLSearchParams(query),
    set: (next, options) => {
      writes.push({ query: next.toString(), replace: options.replace });
      adapter.params = new URLSearchParams(next);
    },
  };
  return { adapter, writes };
}

async function mount(props) {
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  const render = (next) => act(async () => root.render(createElement(PageFrame, next)));
  await render(props);
  return {
    container,
    render,
    tablist: () => container.querySelector('[role="tablist"]'),
    tabs: () => [...container.querySelectorAll('[role="tab"]')],
    shown: () => [...container.querySelectorAll('[data-section]')].map((e) => e.dataset.section),
    unmount: async () => {
      await act(async () => root.unmount());
      container.remove();
    },
  };
}

async function press(target, key) {
  await act(async () => {
    target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
  });
}

test('two or more sections show a tab bar and only the selected section', async () => {
  const { adapter } = memorySearch();
  const view = await mount({ title: 'Activity', sections: three, search: adapter });
  assert.equal(view.tablist().getAttribute('aria-label'), 'Activity');
  assert.deepEqual(
    view.tabs().map((tab) => [tab.textContent, tab.getAttribute('aria-selected')]),
    [
      ['SUMMARY', 'true'],
      ['EVENTS', 'false'],
      ['PERFORMANCE', 'false'],
    ],
  );
  assert.deepEqual(view.shown(), ['summary']);
  assert.equal(view.container.querySelector('h1').textContent, 'Activity');
  await view.unmount();
});

test('a single section or a single feature renders directly with no tablist', async () => {
  const { adapter, writes } = memorySearch('tab=other');
  const one = await mount({ title: 'Cron', sections: [section('jobs')], search: adapter });
  assert.equal(one.tablist(), null);
  assert.equal(one.container.querySelector('[role="tabpanel"]'), null);
  assert.deepEqual(one.shown(), ['jobs']);
  assert.deepEqual(writes, [], 'a page without tabs leaves the URL alone');
  await one.unmount();

  const plain = await mount({
    title: 'Cron',
    search: adapter,
    children: createElement('p', { 'data-section': 'only' }, 'content'),
  });
  assert.equal(plain.tablist(), null);
  assert.deepEqual(plain.shown(), ['only']);
  await plain.unmount();
});

test('?tab= selects its section; selecting writes the URL and the first tab clears it', async () => {
  const { adapter, writes } = memorySearch('boundary=self&tab=events');
  const view = await mount({ title: 'Activity', sections: three, search: adapter });
  assert.deepEqual(view.shown(), ['events']);

  await act(async () => view.tabs()[2].click());
  assert.deepEqual(writes.at(-1), { query: 'boundary=self&tab=performance', replace: true });
  await view.render({ title: 'Activity', sections: three, search: { ...adapter } });
  assert.deepEqual(view.shown(), ['performance']);

  await act(async () => view.tabs()[0].click());
  assert.deepEqual(writes.at(-1), { query: 'boundary=self', replace: true });
  await view.unmount();

  const pushed = memorySearch();
  const pushing = await mount({
    title: 'Activity',
    sections: three,
    search: pushed.adapter,
    tabHistory: 'push',
  });
  await act(async () => pushing.tabs()[1].click());
  assert.deepEqual(pushed.writes, [{ query: 'tab=events', replace: false }]);
  await pushing.unmount();
});

test('an unknown ?tab= falls back to the first section and is replaced out of the URL', async () => {
  const { adapter, writes } = memorySearch('tab=missing&boundary=work');
  const view = await mount({ title: 'Activity', sections: three, search: adapter });
  assert.deepEqual(view.shown(), ['summary']);
  assert.deepEqual(writes, [{ query: 'boundary=work', replace: true }]);
  await view.unmount();
});

test('arrow keys, Home, and End move the selection and focus', async () => {
  const { adapter, writes } = memorySearch();
  let props = { title: 'Activity', sections: three, search: adapter };
  const view = await mount(props);
  const rerender = async () => {
    props = { ...props, search: { ...adapter } };
    await view.render(props);
  };
  view.tabs()[0].focus();
  await press(view.tabs()[0], 'ArrowRight');
  assert.equal(writes.at(-1).query, 'tab=events');
  await rerender();
  assert.equal(document.activeElement, view.tabs()[1]);
  assert.deepEqual(
    view.tabs().map((tab) => tab.tabIndex),
    [-1, 0, -1],
  );

  await press(view.tabs()[1], 'End');
  assert.equal(writes.at(-1).query, 'tab=performance');
  await rerender();
  await press(view.tabs()[2], 'ArrowRight');
  assert.equal(writes.at(-1).query, '', 'ArrowRight wraps to the first tab');
  await rerender();
  await press(view.tabs()[0], 'ArrowLeft');
  assert.equal(writes.at(-1).query, 'tab=performance', 'ArrowLeft wraps to the last tab');
  await rerender();
  await press(view.tabs()[2], 'Home');
  assert.equal(writes.at(-1).query, '');
  await view.unmount();
});

test('embedded in a host the title row is omitted and the tabs and actions stay', async () => {
  const { adapter } = memorySearch('embedded=1&mode=dark');
  const actions = createElement('button', { type: 'button', 'data-action': 'refresh' }, 'Refresh');
  const view = await mount({
    title: 'Activity',
    description: 'What ran',
    actions,
    sections: three,
    search: adapter,
  });
  assert.equal(view.container.querySelector('h1'), null);
  assert.equal(view.container.textContent.includes('What ran'), false);
  assert.ok(view.container.querySelector('[data-action="refresh"]'));
  assert.ok(view.tablist());

  // The caller can state it either way, overriding the hint.
  await view.render({ title: 'Activity', sections: three, search: adapter, hostTitle: false });
  assert.equal(view.container.querySelector('h1').textContent, 'Activity');
  await view.unmount();
});

test('a loading or error status replaces the body and keeps the heading', async () => {
  const { adapter } = memorySearch();
  const view = await mount({
    title: 'Activity',
    actions: createElement('span', { 'data-action': 'picker' }),
    sections: three,
    search: adapter,
    status: createElement('p', { role: 'alert' }, 'Request failed'),
  });
  assert.equal(view.container.querySelector('h1').textContent, 'Activity');
  assert.ok(view.container.querySelector('[data-action="picker"]'));
  assert.equal(view.container.querySelector('[role="alert"]').textContent, 'Request failed');
  assert.equal(view.tablist(), null);
  assert.deepEqual(view.shown(), []);

  // `status={error && …}` without an error passes `false`: the body shows.
  await view.render({ title: 'Activity', sections: three, search: adapter, status: false });
  assert.deepEqual(view.shown(), ['summary']);
  await view.unmount();
});

test('without an adapter the document URL holds the tab and history is replaced', async () => {
  window.history.replaceState(null, '', '/page?tab=events#top');
  const before = window.history.length;
  const view = await mount({ title: 'Activity', sections: three });
  assert.deepEqual(view.shown(), ['events']);
  await act(async () => view.tabs()[2].click());
  assert.equal(`${window.location.pathname}${window.location.search}`, '/page?tab=performance');
  assert.equal(window.location.hash, '#top');
  assert.equal(window.history.length, before, 'selecting a tab adds no history entry');
  assert.deepEqual(view.shown(), ['performance']);

  window.history.replaceState(null, '', '/page?tab=nope');
  await act(async () => window.dispatchEvent(new window.PopStateEvent('popstate')));
  assert.deepEqual(view.shown(), ['summary']);
  assert.equal(window.location.search, '');
  await view.unmount();
});
