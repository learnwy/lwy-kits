import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// Clipboard and download fall back to the page's host; the error boundary shows the kit's notice
// and reports once; client error reports carry only kind, page, and hosted, and never repeat.
const dom = new JSDOM('<!doctype html><body></body>', { url: 'http://localhost/page' });
for (const name of ['window', 'document', 'HTMLElement', 'Node', 'localStorage', 'ErrorEvent']) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { copyText, copyImage } = await loader.load('/src/effects/clipboard.ts');
const { downloadBlob, downloadText } = await loader.load('/src/effects/download.ts');
const { ErrorBoundary, createClientErrorReporter, installErrorCapture, CLIENT_DIAGNOSTICS_PATH } =
  await loader.load('/src/errors/index.ts');

/** A host that records clipboard writes and downloads. */
function recordingHost(outcome = 'saved') {
  const log = [];
  return {
    log,
    clipboard: {
      async write(content) {
        log.push(['clipboard', content]);
      },
    },
    async download(name, content) {
      log.push(['download', name, content]);
      return outcome;
    },
  };
}

const setClipboard = (clipboard) =>
  Object.defineProperty(globalThis, 'navigator', { value: { clipboard }, configurable: true });

test('copy uses the browser clipboard, then the host when the browser refuses', async () => {
  const written = [];
  setClipboard({ writeText: async (text) => written.push(text) });
  const host = recordingHost();
  assert.equal(await copyText('a', { host }), 'copied');
  assert.deepEqual(written, ['a']);
  assert.deepEqual(host.log, []);

  setClipboard({
    writeText: async () => {
      throw new Error('NotAllowedError');
    },
  });
  assert.equal(await copyText('b', { host }), 'copied');
  assert.deepEqual(host.log, [['clipboard', { mime: 'text/plain', text: 'b' }]]);
  assert.equal(await copyText('c', { host: null }), 'denied');

  setClipboard(undefined);
  assert.equal(await copyText('d', { host: null }), 'unsupported');
  const image = new Blob([new Uint8Array([1, 2, 3])], { type: 'image/png' });
  assert.equal(await copyImage(Promise.resolve(image), { host }), 'copied');
  assert.deepEqual(host.log.at(-1), ['clipboard', { mime: 'image/png', base64: 'AQID' }]);
  const refusing = {
    clipboard: {
      write: async () => {
        throw new Error('refused');
      },
    },
  };
  assert.equal(await copyText('e', { host: refusing }), 'denied');
});

test('download goes to the host when there is one, else to a browser link', async () => {
  const host = recordingHost('cancelled');
  assert.equal(
    await downloadText('{"a":1}', 'data.json', 'application/json', { host }),
    'cancelled',
  );
  assert.deepEqual(host.log, [
    ['download', 'data.json', { mime: 'application/json;charset=utf-8', text: '{"a":1}' }],
  ]);
  assert.equal(await downloadBlob(new Blob(['x']), '../x', { host }), 'failed');
  assert.equal(host.log.length, 1, 'a path is refused before the host sees it');

  const clicked = [];
  const revoked = [];
  URL.createObjectURL = () => 'blob:fixture';
  URL.revokeObjectURL = (url) => revoked.push(url);
  dom.window.HTMLAnchorElement.prototype.click = function click() {
    clicked.push([this.download, this.href]);
  };
  // The object URL is revoked after a delay; run it at once so the test does not wait.
  const wait = globalThis.setTimeout;
  globalThis.setTimeout = (task) => task();
  try {
    assert.equal(await downloadText('x', 'x.txt', 'text/plain', { host: null }), 'offered');
  } finally {
    globalThis.setTimeout = wait;
  }
  assert.deepEqual(clicked, [['x.txt', 'blob:fixture']]);
  assert.deepEqual(revoked, ['blob:fixture']);
});

test('client error reports carry kind, page, and hosted only, and never repeat', () => {
  const sent = [];
  let now = 0;
  let page = 'events';
  const report = createClientErrorReporter({
    send: (path, init) => {
      sent.push([path, init.method, JSON.parse(init.body)]);
      return Promise.resolve();
    },
    page: () => page,
    hosted: false,
    now: () => now,
  });
  report('uncaught');
  report('uncaught');
  report('rejection');
  page = null;
  report('render');
  now = 60_000;
  page = 'events';
  report('uncaught');
  assert.deepEqual(sent, [
    [CLIENT_DIAGNOSTICS_PATH, 'POST', { kind: 'uncaught', page: 'events', hosted: false }],
    [CLIENT_DIAGNOSTICS_PATH, 'POST', { kind: 'rejection', page: 'events', hosted: false }],
    [CLIENT_DIAGNOSTICS_PATH, 'POST', { kind: 'render', hosted: false }],
    [CLIENT_DIAGNOSTICS_PATH, 'POST', { kind: 'uncaught', page: 'events', hosted: false }],
  ]);
  for (let index = 0; index < 50; index += 1) {
    now += 60_000;
    report('uncaught');
  }
  // biome-ignore lint/plugin: count is the behavior: the per-document report limit is 20.
  assert.equal(sent.length, 20, 'a document sends at most 20 reports');
});

test('capture reports uncaught errors and rejections by kind, without reading them', () => {
  const target = new dom.window.EventTarget();
  const kinds = [];
  const stop = installErrorCapture((kind) => kinds.push(kind), target);
  target.dispatchEvent(new dom.window.ErrorEvent('error', { message: 'secret /api/x?token=1' }));
  target.dispatchEvent(new dom.window.Event('error'));
  target.dispatchEvent(new dom.window.Event('unhandledrejection'));
  stop();
  target.dispatchEvent(new dom.window.ErrorEvent('error', { message: 'after' }));
  assert.deepEqual(kinds, ['uncaught', 'rejection']);
});

test('the boundary shows the kit notice, reports once, and retries', async () => {
  let broken = true;
  function Page() {
    if (broken) throw new Error('render failed');
    return createElement('p', null, 'page');
  }
  const errors = [];
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  const quiet = console.error;
  console.error = () => {};
  try {
    await act(async () =>
      root.render(
        createElement(ErrorBoundary, { onError: (error) => errors.push(error.message) }, [
          createElement(Page, { key: 'page' }),
        ]),
      ),
    );
  } finally {
    console.error = quiet;
  }
  assert.equal(
    container.querySelector('[role="alert"] h2').textContent,
    'This page is unavailable.',
  );
  assert.deepEqual(errors, ['render failed']);
  broken = false;
  await act(async () => container.querySelector('button').click());
  assert.equal(container.textContent, 'page');
  await act(async () => root.unmount());
});
