import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// What a tool page shares, in the kit so a page moves between a boundary bundle and the web app
// unchanged: `ToolFrame` (its wording and query from a host's `ToolPageContext`, or from props on
// a standalone page), the `Outcome` result type, and `ExtensionRoot`, the entry's host concerns.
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
  'ErrorEvent',
  'localStorage',
]) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { ToolFrame } = await loader.load('/src/components/tool-frame/index.ts');
const { ToolPageContext } = await loader.load('/src/components/page-frame/index.ts');
const { ExtensionRoot } = await loader.load('/src/components/extension-root/index.ts');
const outcome = await loader.load('/src/outcome/index.ts');

async function mount(element) {
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(element));
  return {
    container,
    unmount: () => act(async () => root.unmount()),
  };
}

const sections = ['one', 'two'].map((id) => ({
  id,
  label: id,
  render: () => createElement('p', { 'data-section': id }, id),
}));

/** An in-memory adapter recording every write, standing in for a router's search params. */
function memorySearch(query = '') {
  const writes = [];
  const adapter = {
    params: new URLSearchParams(query),
    set: (next) => {
      writes.push(next.toString());
      adapter.params = new URLSearchParams(next);
    },
  };
  return { adapter, writes };
}

test('a standalone tool page heads itself from props, with the on-device note', async () => {
  const view = await mount(
    createElement(ToolFrame, { title: 'Glob tester', description: 'Match paths.' }, 'body'),
  );
  assert.equal(view.container.querySelector('h1').textContent, 'Glob tester');
  assert.match(view.container.textContent, /Match paths\./);
  assert.equal(
    view.container.querySelector('.lwy-tool-local').textContent,
    'On-device · no input saved',
  );
  assert.match(view.container.textContent, /body/);
  await view.unmount();
});

test("a host's context supplies the wording and its query; a hidden tool never writes it", async () => {
  const routed = memorySearch('tab=two');
  const host = (active) =>
    createElement(
      ToolPageContext.Provider,
      { value: { title: 'JSON', description: 'Format JSON.', active, search: routed.adapter } },
      createElement(ToolFrame, { sections }),
    );
  const shown = await mount(host(true));
  assert.equal(shown.container.querySelector('h1').textContent, 'JSON');
  assert.deepEqual(
    [...shown.container.querySelectorAll('[data-section]')].map((e) => e.dataset.section),
    ['two'],
  );
  await act(async () => shown.container.querySelector('[role="tab"]').click());
  assert.deepEqual(routed.writes, ['']);
  await shown.unmount();

  const hidden = await mount(host(false));
  // The idle query selects the first section and the routed `?tab=` is left alone.
  assert.deepEqual(
    [...hidden.container.querySelectorAll('[data-section]')].map((e) => e.dataset.section),
    ['one'],
  );
  await act(async () => hidden.container.querySelectorAll('[role="tab"]')[1].click());
  assert.deepEqual(routed.writes, ['']);
  await hidden.unmount();
});

test('an outcome is the value or the message, discriminated by ok', () => {
  assert.deepEqual(outcome.ok(3), { ok: true, value: 3 });
  assert.deepEqual(outcome.fail('Not a number.'), { ok: false, error: 'Not a number.' });
});

test('the extension root reports a render failure by kind under its page and offers a retry', async () => {
  const bodies = [];
  globalThis.fetch = async (_url, init) => {
    bodies.push(JSON.parse(init.body));
    return new Response('{}', { status: 200 });
  };
  let broken = true;
  function Page() {
    if (broken) throw new Error('typed secret');
    return createElement('p', null, 'page');
  }
  const quiet = console.error;
  console.error = () => {};
  let view;
  try {
    view = await mount(
      createElement(ExtensionRoot, { page: 'glob-tester', now: () => 0 }, createElement(Page)),
    );
  } finally {
    console.error = quiet;
  }
  assert.ok(view.container.querySelector('[role="alert"]'));
  assert.deepEqual(bodies, [{ kind: 'render', page: 'glob-tester', hosted: false }]);
  broken = false;
  await act(async () => view.container.querySelector('button').click());
  assert.equal(view.container.textContent, 'page');
  await view.unmount();
});

test('ExtensionRoot lays the page out, viewport-bound unless the page grows with its content', async () => {
  const { useDocumentTitle } = await loader.load('/src/hooks/use-document-title/index.ts');
  function Page() {
    useDocumentTitle('Glob tester');
    return createElement(ToolFrame, { title: 'Glob tester' }, 'body');
  }
  const bound = await mount(
    createElement(ExtensionRoot, { page: 'glob-tester', now: () => 0 }, createElement(Page)),
  );
  const frame = bound.container.firstElementChild;
  assert.equal(frame.className, 'lwy-extension-page');
  assert.equal(frame.dataset.height, 'viewport');
  assert.ok(frame.querySelector('h1'));
  assert.equal(document.title, 'Glob tester · lwy');
  assert.equal(document.documentElement.lang, 'en');
  await bound.unmount();

  const grows = await mount(
    createElement(
      ExtensionRoot,
      { page: 'glob-tester', now: () => 0, height: 'content' },
      createElement(Page),
    ),
  );
  assert.equal(grows.container.firstElementChild.dataset.height, 'content');
  await grows.unmount();
});
