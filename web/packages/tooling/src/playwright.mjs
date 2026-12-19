// Node test helper: the one way an lwy browser test launches Playwright's Chromium, serves the
// page under test, and tears both down. Every launch is headless; the channel comes from
// PLAYWRIGHT_CHROMIUM_CHANNEL when it is set (e.g. `chrome` for an installed Chrome), else from the
// caller's default, else Playwright's bundled Chromium. Dependency-free: callers pass their own
// Playwright `chromium` and Vite `preview`. `expectOnlyPanesScroll` is the shared assertion of
// the pane layout rule (board columns, workbench panes) for every consumer's browser tests; the
// dialog, horizontal-scroll, and third-party-request assertions live in `playwright-checks.mjs`.

import assert from 'node:assert/strict';
import { after, before } from 'node:test';

export * from './checks/playwright-checks.mjs';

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
 * Asserts the board/workbench layout rule at the page's current viewport: the page itself does
 * not scroll, at least one pane is taller than its box, and a wheel over that pane scrolls the
 * pane while the page stays put.
 *
 * The page's scroller is the document unless `pageSelector` names the element that scrolls a
 * page inside a shell (the lwy web app's `.app-page`). Throws an `AssertionError` naming
 * what failed.
 *
 * @param {any} page A Playwright `Page`.
 * @param {string} paneSelector Selects every pane (a board column's body, a workbench pane).
 * @param {{ pageSelector?: string }} [options]
 * @returns {Promise<void>}
 */
export async function expectOnlyPanesScroll(page, paneSelector, { pageSelector } = {}) {
  // These callbacks run in the page; this package is type-checked without the DOM library.
  /** @typedef {{ scroll: number, client: number, top: number }} Extent */
  /** @param {[string, string | null]} selectors */
  const inPage = ([panes, scroller]) => {
    /** @type {any} */
    const document = /** @type {any} */ (globalThis).document;
    /** @type {(element: any) => Extent} */
    const extent = (element) => ({
      scroll: element.scrollHeight,
      client: element.clientHeight,
      top: element.scrollTop,
    });
    const outer = scroller ? document.querySelector(scroller) : document.scrollingElement;
    return {
      page: outer ? extent(outer) : null,
      panes: [...document.querySelectorAll(panes)].map(extent),
    };
  };
  /** @returns {Promise<{ page: Extent | null, panes: Extent[] }>} */
  const measure = () => page.evaluate(inPage, [paneSelector, pageSelector ?? null]);
  const before = await measure();
  const outer = before.page;
  assert.ok(outer, `no page scroller matches ${pageSelector}`);
  assert.ok(
    outer.scroll <= outer.client + 1,
    `the page scrolls (${outer.scroll} > ${outer.client}); only panes should`,
  );
  const tall = before.panes.findIndex((pane) => pane.scroll > pane.client + 1);
  assert.ok(tall >= 0, `no pane of ${before.panes.length} (${paneSelector}) overflows its box`);
  await page.locator(paneSelector).nth(tall).hover();
  await page.mouse.wheel(0, 240);
  /** @param {[string, number]} target */
  const paneScrolled = ([panes, index]) =>
    /** @type {any} */ (globalThis).document.querySelectorAll(panes)[index].scrollTop > 0;
  await page.waitForFunction(paneScrolled, [paneSelector, tall]);
  const after = await measure();
  assert.equal(after.page?.top, outer.top, 'the wheel scrolled the page, not only the pane');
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
