// Node test helper: the one way an lwy browser test launches Playwright's Chromium, serves the
// page under test, and tears both down. Every launch is headless; the channel comes from
// PLAYWRIGHT_CHROMIUM_CHANNEL when it is set (e.g. `chrome` for an installed Chrome), else from the
// caller's default, else Playwright's bundled Chromium. Dependency-free: callers pass their own
// Playwright `chromium` and Vite `preview`.

import { after, before } from 'node:test';

/** The environment variable that selects a Chromium channel for every browser test. */
export const CHANNEL_VARIABLE = 'PLAYWRIGHT_CHROMIUM_CHANNEL';

/**
 * @typedef {object} LaunchChoice
 * @property {string} [channel] The channel when the environment names none; omit for the bundled
 *   Chromium.
 * @property {Record<string, string | undefined>} [env] The environment to read the channel from.
 */

/**
 * @param {LaunchChoice} [choice]
 * @returns {{ headless: true, channel?: string }} Options for `chromium.launch`.
 */
export function launchOptions({ channel, env = process.env } = {}) {
  const selected = env[CHANNEL_VARIABLE] || channel;
  return selected ? { headless: true, channel: selected } : { headless: true };
}

/**
 * @template Browser
 * @param {{ launch: (options: object) => Promise<Browser> }} chromium Playwright's `chromium`.
 * @param {LaunchChoice} [choice]
 * @returns {Promise<Browser>}
 */
export function launchBrowser(chromium, choice) {
  // biome-ignore lint/plugin: this helper is the one owner of browser launch options.
  return chromium.launch(launchOptions(choice));
}

/**
 * Runs `use` with a freshly launched browser and closes it afterwards, also when `use` throws.
 *
 * @template Browser, Result
 * @param {{ launch: (options: object) => Promise<Browser & { close: () => Promise<void> }> }} chromium
 * @param {LaunchChoice} choice
 * @param {(browser: Browser) => Promise<Result>} use
 * @returns {Promise<Result>}
 */
export async function withBrowser(chromium, choice, use) {
  const browser = await launchBrowser(chromium, choice);
  try {
    return await use(browser);
  } finally {
    await browser.close();
  }
}

/**
 * @typedef {object} Served
 * @property {string} origin The base URL the page is served under, e.g. `http://127.0.0.1:5173`.
 * @property {() => Promise<void>} close Stops the server.
 */

/**
 * Serves a built Vite app on an ephemeral loopback port.
 *
 * @param {object} options
 * @param {(config: object) => Promise<any>} options.preview Vite's `preview`, from the caller's
 *   installed Vite.
 * @param {string} options.root The app's root directory.
 * @param {string} options.configFile The Vite config that names the build to serve.
 * @returns {Promise<Served>}
 */
export async function startPreview({ preview, root, configFile }) {
  const server = await preview({ root, configFile, preview: { host: '127.0.0.1', port: 0 } });
  return {
    origin: `http://127.0.0.1:${server.httpServer.address().port}`,
    close: () => new Promise((resolve) => server.httpServer.close(resolve)),
  };
}

/**
 * @template Browser
 * @typedef {object} BrowserSession
 * @property {Browser} browser The test file's browser; set once its `before` hook has run.
 * @property {string} origin The served page's base URL, or `''` without a server.
 */

/**
 * Registers `before`/`after` hooks that give the calling test file one browser and, when `serve`
 * is passed, one server. The `after` hook closes the browser, then the server. Read the session's
 * fields in tests, not in another root-level `before` hook: node:test runs those concurrently.
 *
 * @template Browser
 * @param {{ launch: (options: object) => Promise<Browser & { close: () => Promise<void> }> }} chromium
 * @param {LaunchChoice & { serve?: () => Promise<Served> }} [options]
 * @returns {BrowserSession<Browser>}
 */
export function browserForFile(chromium, { serve, ...choice } = {}) {
  /** @type {any} */
  const session = { browser: undefined, origin: '' };
  /** @type {Served | undefined} */
  let served;
  before(async () => {
    if (serve) {
      served = await serve();
      session.origin = served.origin;
    }
    session.browser = await launchBrowser(chromium, choice);
  });
  after(async () => {
    await session.browser?.close();
    await served?.close();
  });
  return session;
}
