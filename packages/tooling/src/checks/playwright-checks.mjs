// Browser-test assertions every lwy page shares: dialog dismissal (Escape, backdrop, focus
// return), no horizontal scroll at the current viewport, and a guard that fails on requests to
// origins the page has no business calling. Dependency-free like the rest of
// `@learnwy/tooling/playwright`: callers pass Playwright's own `page` and locators. Each assertion
// throws an `AssertionError` naming what failed.

import assert from 'node:assert/strict';

/** How long a dismissal or focus return may take by default, in milliseconds. */
const SETTLE_MS = 2000;
const POLL_MS = 50;

/** @param {number} ms */
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/**
 * Polls `probe` until it returns true; false when it never does within `timeout` ms.
 *
 * @param {() => Promise<boolean>} probe
 * @param {number} timeout
 * @returns {Promise<boolean>}
 */
async function eventually(probe, timeout) {
  const polls = Math.max(1, Math.ceil(timeout / POLL_MS));
  for (let attempt = 0; attempt < polls; attempt += 1) {
    if (await probe()) return true;
    await pause(POLL_MS);
  }
  return false;
}

/**
 * @param {any} page
 * @param {any} target A selector or a locator.
 * @returns {any} A locator.
 */
const locate = (page, target) => (typeof target === 'string' ? page.locator(target) : target);

/**
 * Asserts the kit's dialog contract through `opener` (a locator that opens the dialog): Escape
 * closes it, a click on the backdrop closes it, and each time focus returns to the opener.
 *
 * The backdrop click lands at a viewport corner outside the dialog's box, or on `backdrop` (a
 * selector or locator) near its top-left corner when the caller names one.
 *
 * @param {any} page A Playwright `Page`.
 * @param {any} opener A Playwright `Locator` whose click opens the dialog.
 * @param {{ dialog?: any, backdrop?: any, timeout?: number }} [options] `dialog` defaults to
 *   an open native `<dialog>` (the kit's Dialog and Drawer) or a `[role="dialog"]` element;
 *   `timeout` (ms, default 2000) bounds each open, close, and focus return.
 * @returns {Promise<void>}
 */
export async function expectDialogDismissal(
  page,
  opener,
  { dialog, backdrop, timeout = SETTLE_MS } = {},
) {
  const box = locate(page, dialog ?? 'dialog[open], [role="dialog"]');
  const open = async () => {
    await opener.click();
    assert.ok(
      await eventually(() => box.isVisible(), timeout),
      'the opener did not open the dialog',
    );
  };
  /** @param {string} how */
  const expectClosed = async (how) => {
    assert.ok(
      await eventually(async () => !(await box.isVisible()), timeout),
      `${how} left the dialog open`,
    );
    /** @param {any} element */
    const focused = (element) => element === element.ownerDocument.activeElement;
    assert.ok(
      await eventually(() => opener.evaluate(focused), timeout),
      `focus did not return to the opener after ${how}`,
    );
  };

  await open();
  await page.keyboard.press('Escape');
  await expectClosed('Escape');

  await open();
  if (backdrop) {
    await locate(page, backdrop).click({ position: { x: 4, y: 4 } });
  } else {
    await page.mouse.click(...(await outsidePoint(page, box)));
  }
  await expectClosed('a backdrop click');
}

/**
 * A viewport corner the dialog's box does not cover.
 *
 * @param {any} page
 * @param {any} box
 * @returns {Promise<[number, number]>}
 */
async function outsidePoint(page, box) {
  const bounds = await box.boundingBox();
  const viewport = page.viewportSize() ?? { width: 1280, height: 720 };
  /** @type {[number, number][]} */
  const corners = [
    [4, 4],
    [viewport.width - 4, 4],
    [4, viewport.height - 4],
    [viewport.width - 4, viewport.height - 4],
  ];
  /** @param {[number, number]} point */
  const inside = ([x, y]) =>
    bounds !== null &&
    x >= bounds.x &&
    x <= bounds.x + bounds.width &&
    y >= bounds.y &&
    y <= bounds.y + bounds.height;
  const corner = corners.find((point) => !inside(point));
  assert.ok(corner, 'the dialog covers every viewport corner; name its backdrop');
  return corner;
}

/** @typedef {{ scroll: number, client: number }} Width */

/**
 * Asserts nothing scrolls sideways at the page's current viewport: the document, and also
 * `scroller` (a selector or locator) when the page scrolls inside a shell element.
 *
 * @param {any} page A Playwright `Page`.
 * @param {{ scroller?: any }} [options]
 * @returns {Promise<void>}
 */
export async function expectNoHorizontalScroll(page, { scroller } = {}) {
  /** @param {any} element @returns {Width} */
  const width = (element) => ({ scroll: element.scrollWidth, client: element.clientWidth });
  /** @type {Width} */
  const documentWidth = await page.evaluate(() => {
    const root = /** @type {any} */ (globalThis).document.documentElement;
    return { scroll: root.scrollWidth, client: root.clientWidth };
  });
  assert.ok(
    documentWidth.scroll <= documentWidth.client,
    `the document scrolls sideways (scrollWidth ${documentWidth.scroll} > clientWidth ${documentWidth.client})`,
  );
  if (scroller === undefined) return;
  const element = locate(page, scroller);
  assert.ok((await element.count()) > 0, `no element matches the scroller ${String(scroller)}`);
  /** @type {Width} */
  const own = await element.first().evaluate(width);
  assert.ok(
    own.scroll <= own.client,
    `the scroller ${String(scroller)} scrolls sideways (scrollWidth ${own.scroll} > clientWidth ${own.client})`,
  );
}

/**
 * @typedef {object} RequestGuard
 * @property {() => string[]} violations The blocked request URLs, in order.
 * @property {() => void} assertNone Throws when any request was blocked.
 */

/** Schemes a page loads without a network origin. */
const LOCAL_SCHEMES = new Set(['data:', 'blob:', 'about:']);

/** A URL without its fragment: the document a `file:` page is. */
const documentOf = (/** @type {URL} */ url) => `${url.protocol}//${url.host}${url.pathname}`;

/**
 * Aborts and records every request that is not the page's own: its first navigation (the test's
 * `goto`, made while the page is still `about:blank`), its origin once it has one (an `http:`
 * page), or its own document (a `file:` page, whose origin is opaque, so only that exact file
 * passes and any other file is reported). `data:`, `blob:`, and `about:` always pass. List any
 * other origin the page may call, such as a daemon on a second port; a listed `file:` URL admits
 * that one file.
 *
 * @param {any} page A Playwright `Page`.
 * @param {string[]} [allowedOrigins] Origins or URLs whose origin may be requested.
 * @returns {Promise<RequestGuard>}
 */
export async function failOnThirdPartyRequests(page, allowedOrigins = []) {
  const listed = allowedOrigins.map((origin) => new URL(origin));
  const allowedOrigin = new Set(
    listed.filter((url) => url.protocol !== 'file:').map((url) => url.origin),
  );
  const allowedFile = new Set(
    listed.filter((url) => url.protocol === 'file:').map((url) => documentOf(url)),
  );
  /** @type {string[]} */
  const blocked = [];
  /** @param {any} request */
  const permitted = (request) => {
    const url = new URL(request.url());
    if (LOCAL_SCHEMES.has(url.protocol)) return true;
    if (url.protocol === 'file:') {
      if (allowedFile.has(documentOf(url))) return true;
    } else if (allowedOrigin.has(url.origin)) return true;
    const current = page.url();
    if (current === 'about:blank') return Boolean(request.isNavigationRequest?.());
    const own = new URL(current);
    if (own.protocol === 'file:') return documentOf(own) === documentOf(url);
    return own.protocol.startsWith('http') && own.origin === url.origin;
  };
  /** @param {any} route */
  const guard = async (route) => {
    const request = route.request();
    const address = request.url();
    if (permitted(request)) return route.continue();
    blocked.push(address);
    return route.abort('blockedbyclient');
  };
  await page.route('**/*', guard);
  return {
    violations: () => [...blocked],
    assertNone: () =>
      assert.deepEqual(
        blocked,
        [],
        `the page requested third-party origins: ${blocked.join(', ')}`,
      ),
  };
}
