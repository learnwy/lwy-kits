import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

const dom = new JSDOM('<!doctype html><body></body>', {
  url: 'http://localhost/harnesses',
  pretendToBeVisual: true,
});
for (const name of 'window document navigator HTMLElement Node KeyboardEvent Event'.split(' ')) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { PageFrame } = await loader.load('/src/components/page-frame/index.ts');
const { SplitPage } = await loader.load('/src/components/split-page/index.ts');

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

test('clicking the active tab or switching tabs resets outer and SplitPage scrollTop to 0 and avoids tablist scroll trapping', async () => {
  const { adapter, writes } = memorySearch();
  const outerScroll = document.createElement('div');
  document.body.append(outerScroll);
  const root = createRoot(outerScroll);

  const sections = [
    {
      id: 'profiles',
      label: 'Profiles',
      render: () =>
        createElement(
          SplitPage,
          { aside: createElement('div', null, 'left list'), asideLabel: 'List' },
          createElement('div', null, 'right detail'),
        ),
    },
    {
      id: 'hosts',
      label: 'Hosts',
      render: () => createElement('div', { 'data-scroll-pane': '' }, 'hosts matrix'),
    },
  ];

  const renderFrame = () =>
    act(async () =>
      root.render(
        createElement(PageFrame, {
          title: 'Harnesses',
          sections,
          search: { ...adapter },
        }),
      ),
    );

  await renderFrame();

  const tablist = outerScroll.querySelector('[role="tablist"]');
  assert.ok(tablist);
  assert.ok(
    !tablist.className.includes('overflow-x-auto'),
    'tablist must not trap Magic Mouse wheel gestures in a horizontal scroll box',
  );

  // 1. Simulate scrolling down both the outer page and the SplitPage panes, then clicking the active tab.
  outerScroll.scrollTop = 240;
  const panes = [...outerScroll.querySelectorAll('[data-scroll-pane]')];
  assert.equal(panes.length, 2);
  panes[0].scrollTop = 120;
  panes[1].scrollTop = 360;

  const tabs = () => [...outerScroll.querySelectorAll('[role="tab"]')];
  await act(async () => tabs()[0].click());
  assert.equal(outerScroll.scrollTop, 0, 'outer scroll container resets on active tab click');
  assert.equal(panes[0].scrollTop, 0, 'aside pane resets on active tab click');
  assert.equal(panes[1].scrollTop, 0, 'detail pane resets on active tab click');
  assert.equal(writes.length, 0, 'clicking already-active tab does not push duplicate URL state');

  // 2. Switch to right tab, scroll down, then switch back to left tab -> both reset to top.
  await act(async () => tabs()[1].click());
  await renderFrame();
  outerScroll.scrollTop = 180;
  const hostPane = outerScroll.querySelector('[data-scroll-pane]');
  hostPane.scrollTop = 95;

  await act(async () => tabs()[0].click());
  await renderFrame();
  assert.equal(outerScroll.scrollTop, 0, 'outer scroll resets when returning to first tab');
  for (const pane of outerScroll.querySelectorAll('[data-scroll-pane]')) {
    assert.equal(pane.scrollTop, 0, 'newly mounted SplitPage panes start at scrollTop 0');
  }

  await act(async () => root.unmount());
  outerScroll.remove();
});
