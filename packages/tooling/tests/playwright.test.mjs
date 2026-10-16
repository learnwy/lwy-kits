import assert from 'node:assert/strict';
import { describe, test } from 'node:test';
import { launchOptions, startPreview, browserForFile, withBrowser } from '@lwy/tooling/playwright';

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
