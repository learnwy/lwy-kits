import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  expectDialogDismissal,
  expectNoHorizontalScroll,
  failOnThirdPartyRequests,
} from '@lwy/tooling/playwright';

/**
 * A stand-in page with one dialog. The options say what the dialog does: whether Escape and a
 * backdrop click close it, and whether closing returns focus to the opener.
 */
function dialogPage({ escapeCloses = true, backdrop = true, focus = true } = {}) {
  const document = { activeElement: null };
  const openerElement = { ownerDocument: document };
  const state = { open: false, clicks: [] };
  const close = () => {
    state.open = false;
    if (focus) document.activeElement = openerElement;
  };
  const dialog = {
    isVisible: async () => state.open,
    boundingBox: async () => ({ x: 100, y: 100, width: 400, height: 300 }),
  };
  const opener = {
    click: async () => {
      state.open = true;
      document.activeElement = null;
    },
    evaluate: async (probe) => probe(openerElement),
  };
  const page = {
    locator: () => dialog,
    viewportSize: () => ({ width: 800, height: 600 }),
    keyboard: {
      press: async (key) => {
        if (key === 'Escape' && escapeCloses) close();
      },
    },
    mouse: {
      click: async (x, y) => {
        state.clicks.push([x, y]);
        if (backdrop) close();
      },
    },
  };
  return { page, opener, state };
}

test('expectDialogDismissal passes a dialog that closes and returns focus', async () => {
  const { page, opener, state } = dialogPage();
  await expectDialogDismissal(page, opener);
  // The backdrop click landed outside the dialog's box.
  assert.deepEqual(state.clicks, [[4, 4]]);
});

test('expectDialogDismissal names each broken part of the contract', async () => {
  const quick = { timeout: 50 };
  const noEscape = dialogPage({ escapeCloses: false });
  await assert.rejects(
    expectDialogDismissal(noEscape.page, noEscape.opener, quick),
    /Escape left the dialog open/,
  );
  const noBackdrop = dialogPage({ backdrop: false });
  await assert.rejects(
    expectDialogDismissal(noBackdrop.page, noBackdrop.opener, quick),
    /a backdrop click left the dialog open/,
  );
  const noFocus = dialogPage({ focus: false });
  await assert.rejects(
    expectDialogDismissal(noFocus.page, noFocus.opener, quick),
    /focus did not return to the opener after Escape/,
  );
});

/** A stand-in page whose document and `.console-page` have the given widths. */
function widthPage(documentWidth, scrollerWidth) {
  const scroller = {
    count: async () => (scrollerWidth ? 1 : 0),
    first: () => ({ evaluate: async (measure) => measure(scrollerWidth) }),
  };
  return {
    evaluate: async () => documentWidth,
    locator: () => scroller,
  };
}

test('expectNoHorizontalScroll checks the document and the named scroller', async () => {
  const fits = { scrollWidth: 390, clientWidth: 390 };
  const wide = { scrollWidth: 520, clientWidth: 390 };
  await expectNoHorizontalScroll(widthPage({ scroll: 390, client: 390 }, fits), {
    scroller: '.console-page',
  });
  await assert.rejects(
    expectNoHorizontalScroll(widthPage({ scroll: 520, client: 390 })),
    /the document scrolls sideways \(scrollWidth 520 > clientWidth 390\)/,
  );
  await assert.rejects(
    expectNoHorizontalScroll(widthPage({ scroll: 390, client: 390 }, wide), {
      scroller: '.console-page',
    }),
    /the scroller \.console-page scrolls sideways \(scrollWidth 520 > clientWidth 390\)/,
  );
  await assert.rejects(
    expectNoHorizontalScroll(widthPage({ scroll: 390, client: 390 }, null), {
      scroller: '.missing',
    }),
    /no element matches the scroller \.missing/,
  );
});

/**
 * A stand-in page at `url` that replays requests through the installed route handler; `goto`
 * replays a navigation and then moves the page to its address, as a real navigation does.
 */
function routedPage(url) {
  const outcomes = [];
  let handler;
  let current = url;
  const replay = (address, navigation) =>
    handler({
      request: () => ({ url: () => address, isNavigationRequest: () => navigation }),
      continue: async () => outcomes.push(['continue', address]),
      abort: async (reason) => outcomes.push(['abort', address, reason]),
    });
  return {
    page: {
      url: () => current,
      route: async (pattern, guard) => {
        assert.equal(pattern, '**/*');
        handler = guard;
      },
    },
    outcomes,
    goto: async (address) => {
      await replay(address, true);
      current = address;
    },
    request: (address) => replay(address, false),
  };
}

test('failOnThirdPartyRequests passes the page, listed, and local origins', async () => {
  const routed = routedPage('http://127.0.0.1:4173/tools');
  const guard = await failOnThirdPartyRequests(routed.page, ['http://127.0.0.1:3456/']);
  for (const address of [
    'http://127.0.0.1:4173/assets/app.js',
    'http://127.0.0.1:3456/api/health',
    'data:image/png;base64,AAAA',
    'blob:http://127.0.0.1:4173/0f0f',
  ]) {
    await routed.request(address);
  }
  assert.ok(routed.outcomes.every(([kind]) => kind === 'continue'));
  assert.deepEqual(guard.violations(), []);
  guard.assertNone();
});

test('failOnThirdPartyRequests passes a file page itself with nothing listed', async () => {
  const routed = routedPage('about:blank');
  const guard = await failOnThirdPartyRequests(routed.page);
  await routed.goto('file:///work/dist/tool.html');
  await routed.request('file:///work/dist/tool.html#section');
  await routed.request('data:image/svg+xml,%3Csvg%3E');
  assert.ok(
    routed.outcomes.every(([kind]) => kind === 'continue'),
    routed.outcomes.join(';'),
  );
  guard.assertNone();
});

test('failOnThirdPartyRequests reports another file and an off-origin request', async () => {
  const routed = routedPage('about:blank');
  const guard = await failOnThirdPartyRequests(routed.page, []);
  await routed.goto('file:///work/dist/tool.html');
  await routed.request('file:///work/dist/other.js');
  await routed.request('https://cdn.example.com/lib.js');
  assert.deepEqual(guard.violations(), [
    'file:///work/dist/other.js',
    'https://cdn.example.com/lib.js',
  ]);
});

test('failOnThirdPartyRequests aborts and reports a third-party request', async () => {
  const routed = routedPage('http://127.0.0.1:4173/');
  const guard = await failOnThirdPartyRequests(routed.page, []);
  await routed.request('https://fonts.googleapis.com/css2?family=Inter');
  assert.deepEqual(routed.outcomes, [
    ['abort', 'https://fonts.googleapis.com/css2?family=Inter', 'blockedbyclient'],
  ]);
  assert.deepEqual(guard.violations(), ['https://fonts.googleapis.com/css2?family=Inter']);
  assert.throws(() => guard.assertNone(), /third-party origins: https:\/\/fonts\.googleapis\.com/);
});
