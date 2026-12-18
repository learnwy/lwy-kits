import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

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
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { PageFrame, ToolPageContext, useOpenSection, useSelectedSection } = await loader.load(
  '/src/components/page-frame/index.ts',
);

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

test('embedded in a host the title row is hidden and the actions become the header bar', async () => {
  const { adapter } = memorySearch('embedded=1&mode=dark');
  const actions = createElement('button', { type: 'button', 'data-action': 'refresh' }, 'Refresh');
  const view = await mount({
    title: 'Activity',
    description: 'What ran',
    actions,
    sections: three,
    search: adapter,
  });
  // The host's breadcrumb shows the title; the heading stays for assistive technology only.
  const heading = view.container.querySelector('h1');
  assert.equal(heading.textContent, 'Activity');
  assert.equal(heading.className, 'sr-only');
  assert.equal(view.container.textContent.includes('What ran'), false);
  const bar = view.container.querySelector('[data-part="page-bar"]');
  assert.ok(bar.querySelector('[data-action="refresh"]'), 'the actions are in the header bar');
  assert.ok(view.tablist());

  // The caller can state it either way, overriding the hint.
  await view.render({ title: 'Activity', sections: three, search: adapter, hostTitle: false });
  assert.equal(view.container.querySelector('h1').className.includes('sr-only'), false);
  assert.equal(view.container.querySelector('h1').textContent, 'Activity');
  assert.equal(view.container.querySelector('[data-part="page-bar"]'), null);
  await view.unmount();
});

test('embedded with no actions there is no header bar, only the hidden heading', async () => {
  const { adapter } = memorySearch('embedded=1');
  const view = await mount({ title: 'Activity', sections: three, search: adapter });
  assert.equal(view.container.querySelector('[data-part="page-bar"]'), null);
  assert.equal(view.container.querySelector('h1').className, 'sr-only');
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

test('a shown tab row is published for the workbench height; no row, no offset', async () => {
  const { adapter } = memorySearch('embedded=1');
  const frame = (view) => view.container.querySelector('.lwy-page-frame');
  const view = await mount({ title: 'Activity', sections: three, search: adapter });
  assert.equal(frame(view).hasAttribute('data-page-tabs'), true);
  assert.ok(view.tablist().classList.contains('lwy-page-tabs'), 'the row the CSS sizes');
  await view.render({ title: 'Activity', sections: [section('only')], search: adapter });
  assert.equal(frame(view).hasAttribute('data-page-tabs'), false);
  await view.render({
    title: 'Activity',
    sections: three,
    search: adapter,
    status: createElement('p', null, 'Loading'),
  });
  assert.equal(frame(view).hasAttribute('data-page-tabs'), false);
  await view.unmount();
});

/** Mounts `PageFrame` under a page component that takes `useOpenSection(options)` as `open`. */
async function mountOpener(options, wrap = (element) => element) {
  const opener = {};
  function Page() {
    opener.open = useOpenSection(options);
    return createElement(PageFrame, { title: 'Colors', sections: three, search: options?.search });
  }
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(wrap(createElement(Page))));
  const shown = () =>
    [...container.querySelectorAll('[data-section]')].map((e) => e.dataset.section);
  const unmount = async () => {
    await act(async () => root.unmount());
    container.remove();
  };
  return { open: (id) => act(async () => opener.open(id)), shown, unmount };
}

test('useOpenSection opens a section from page code through the frame’s own query', async () => {
  window.history.replaceState(null, '', '/page?view=1');
  const before = window.history.length;
  const view = await mountOpener();
  assert.deepEqual(view.shown(), ['summary']);
  await view.open('performance');
  assert.deepEqual(view.shown(), ['performance']);
  assert.equal(window.location.search, '?view=1&tab=performance');
  assert.equal(window.history.length, before, 'opening replaces, as selecting a tab does');
  await view.open('summary');
  assert.deepEqual(view.shown(), ['summary']);
  await view.unmount();

  // A page's own adapter, written as the page asks: here a history entry per open.
  const { adapter, writes } = memorySearch();
  const own = await mountOpener({ search: adapter, history: 'push' });
  await own.open('events');
  await own.open('events');
  assert.deepEqual(writes, [{ query: 'tab=events', replace: false }], 'the open one is a no-op');
  await own.unmount();
});

test('useOpenSection writes a host’s tool query, and never while the tool is hidden', async () => {
  const host = memorySearch();
  const page = (active) => (element) =>
    createElement(
      ToolPageContext.Provider,
      { value: { title: 'Colors', description: '', active, search: host.adapter } },
      element,
    );
  const routed = await mountOpener(undefined, page(true));
  await routed.open('events');
  assert.deepEqual(host.writes, [{ query: 'tab=events', replace: true }]);
  await routed.unmount();
  const hidden = await mountOpener(undefined, page(false));
  await hidden.open('performance');
  assert.equal(host.writes.length, 1, 'a kept-alive hidden tool leaves the routed query alone');
  await hidden.unmount();
});

/** Renders the id `useSelectedSection(ids, options)` reads, under `wrap`. */
async function readSelected(ids, options, wrap = (element) => element) {
  const seen = {};
  function Page() {
    seen.id = useSelectedSection(ids, options);
    return null;
  }
  const container = document.createElement('div');
  const root = createRoot(container);
  await act(async () => root.render(wrap(createElement(Page))));
  await act(async () => root.unmount());
  return seen.id;
}

test('useSelectedSection reads the query the frame reads; missing or unknown is the first', async () => {
  const ids = ['summary', 'events', 'performance'];
  window.history.replaceState(null, '', '/page?tab=events');
  assert.equal(await readSelected(ids), 'events', 'the document’s own query');
  window.history.replaceState(null, '', '/page?tab=nothing');
  assert.equal(await readSelected(ids), 'summary', 'an unknown id is the first section');
  window.history.replaceState(null, '', '/page');
  assert.equal(await readSelected(ids), 'summary', 'no tab is the first section');

  // A page's own adapter wins over the document's.
  window.history.replaceState(null, '', '/page?tab=events');
  const { adapter } = memorySearch('tab=performance');
  assert.equal(await readSelected(ids, { search: adapter }), 'performance');

  // A host's tool query wins over the document's, and a hidden tool reads as the first section.
  const host = memorySearch('tab=performance');
  const page = (active) => (element) =>
    createElement(
      ToolPageContext.Provider,
      { value: { title: 'Colors', description: '', active, search: host.adapter } },
      element,
    );
  assert.equal(await readSelected(ids, undefined, page(true)), 'performance');
  assert.equal(await readSelected(ids, undefined, page(false)), 'summary');
  window.history.replaceState(null, '', '/page');
});

test('tab buttons carry a pointer cursor so the hover affordance matches their action', async () => {
  const { adapter } = memorySearch();
  const view = await mount({ title: 'Activity', sections: three, search: adapter });
  const tabs = view.tabs();
  assert.ok(tabs.length > 1, 'renders the section tabs');
  for (const tab of tabs) {
    assert.ok(tab.classList.contains('cursor-pointer'), 'each tab is a pointer target');
  }
  await view.unmount();
});

test('the section tab row is sticky and settles below the action bar when one is rendered', () => {
  const css = readFileSync(
    packagePath('src/components/page-frame/page-frame.css', import.meta.url),
    'utf8',
  ).replace(/\/\*[\s\S]*?\*\//g, '');
  const tabRule = css.match(/\.lwy-page-tabs\s*\{([^}]*)\}/);
  assert.ok(tabRule, 'the tab row has its own rule');
  assert.match(tabRule[1], /position:\s*sticky/);
  assert.match(tabRule[1], /top:\s*0/);
  assert.match(tabRule[1], /z-index:\s*10/);
  const belowBar = css.match(/\.lwy-page-frame\[data-page-bar\]\s*\.lwy-page-tabs\s*\{([^}]*)\}/);
  assert.ok(belowBar, 'a framed action bar pushes the sticky tabs below it');
  assert.match(belowBar[1], /top:\s*var\(--lwy-page-bar-offset\)/);
});
