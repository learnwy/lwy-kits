import assert from 'node:assert/strict';
import { describe, test } from 'node:test';
import {
  browserForFile,
  expectOnlyPanesScroll,
  launchOptions,
  startPreview,
  withBrowser,
} from '@learnwy/tooling/playwright';

/** A stand-in for Playwright's `chromium` that records each launch and close. */
function fakeChromium(events) {
  return {
    launch: async (options) => {
      events.push(['launch', options]);
      return { close: async () => events.push(['close']) };
    },
  };
}

/** A stand-in for Vite's `preview` serving on port 4321. */
function fakePreview(events) {
  return async (config) => {
    events.push(['preview', config]);
    return {
      httpServer: {
        address: () => ({ port: 4321 }),
        close: (done) => {
          events.push(['stop']);
          done();
        },
      },
    };
  };
}

test('every launch is headless; the environment channel wins over the caller default', () => {
  assert.deepEqual(launchOptions({ env: {} }), { headless: true });
  assert.deepEqual(launchOptions({ channel: 'chrome', env: {} }), {
    headless: true,
    channel: 'chrome',
  });
  assert.deepEqual(
    launchOptions({ channel: 'chrome', env: { PLAYWRIGHT_CHROMIUM_CHANNEL: 'msedge' } }),
    { headless: true, channel: 'msedge' },
  );
});

test('withBrowser closes the browser even when the test body throws', async () => {
  const events = [];
  await assert.rejects(
    withBrowser(fakeChromium(events), { env: {} }, async () => {
      throw new Error('assertion failed');
    }),
    /assertion failed/,
  );
  assert.deepEqual(events, [['launch', { headless: true }], ['close']]);
});

test('startPreview serves on an ephemeral loopback port and reports its origin', async () => {
  const events = [];
  const served = await startPreview({
    preview: fakePreview(events),
    root: '/app/',
    configFile: '/app/vite.config.ts',
  });
  assert.equal(served.origin, 'http://127.0.0.1:4321');
  await served.close();
  assert.deepEqual(events, [
    [
      'preview',
      {
        root: '/app/',
        configFile: '/app/vite.config.ts',
        preview: { host: '127.0.0.1', port: 0 },
      },
    ],
    ['stop'],
  ]);
});

/** A stand-in page whose layout reads as `layout`; a wheel scrolls the first pane by `wheel`. */
function fakePage(layout, wheel = 0) {
  return {
    evaluate: async () => structuredClone(layout),
    locator: () => ({ nth: () => ({ hover: async () => {} }) }),
    mouse: {
      wheel: async () => {
        layout.panes[0].top += wheel;
      },
    },
    waitForFunction: async () => {
      if (layout.panes[0].top === 0) throw new Error('timed out waiting for the pane to scroll');
    },
  };
}

test('expectOnlyPanesScroll refuses a scrolling page and a layout with no overflowing pane', async () => {
  const fits = { scroll: 800, client: 800, top: 0 };
  await assert.rejects(
    expectOnlyPanesScroll(
      fakePage({ page: { scroll: 1600, client: 800, top: 0 }, panes: [fits] }),
      '.pane',
    ),
    /the page scrolls/,
  );
  await assert.rejects(
    expectOnlyPanesScroll(fakePage({ page: fits, panes: [{ ...fits }] }), '.pane'),
    /no pane of 1/,
  );
  await expectOnlyPanesScroll(
    fakePage({ page: { ...fits }, panes: [{ scroll: 2000, client: 600, top: 0 }] }, 240),
    '.pane',
  );
});

describe('browserForFile', () => {
  const events = [];
  const session = browserForFile(fakeChromium(events), {
    env: {},
    serve: () => startPreview({ preview: fakePreview(events), root: '/r/', configFile: '/r/v' }),
  });

  test('serves first, then launches one browser for the file', () => {
    assert.equal(session.origin, 'http://127.0.0.1:4321');
    assert.ok(session.browser);
    assert.deepEqual(
      events.map(([name]) => name),
      ['preview', 'launch'],
    );
  });
});
