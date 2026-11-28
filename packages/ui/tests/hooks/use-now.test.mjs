import assert from 'node:assert/strict';
import { mock, test } from 'node:test';
import { createElement as h, useLayoutEffect } from 'react';
import { act, load, mount } from '#tests/support/dom.mjs';

// The ticking clock hooks over an injected clock and Node's mocked `setInterval`: they read on
// mount, on each tick while running, and when the tab becomes visible again, and `refresh`
// stores the instant it returns. `useToday` is the civil day in the person's time zone.
const { ClockProvider, useNow, useTickingNow, useToday } = await load(
  '/src/hooks/use-clock/index.ts',
);
const { usePreferences } = await load('/src/hooks/use-preferences/index.ts');

/** A clock whose time the test moves. */
function testClock(start) {
  const clock = { time: start, now: () => clock.time };
  return clock;
}

const shown = (view) => view.container.querySelector('output').textContent;
const tick = (ms) => act(async () => mock.timers.tick(ms));
const tabShown = () =>
  act(async () => document.dispatchEvent(new window.Event('visibilitychange')));

test('useTickingNow reads on mount, ticks while running, rereads on a visible tab, and refreshes', async (t) => {
  mock.timers.enable({ apis: ['setInterval'] });
  t.after(() => mock.timers.reset());
  const clock = testClock(1_000);
  const probe = {};
  function Meter({ running }) {
    const [now, refresh] = useTickingNow({ everyMs: 250, running });
    probe.refresh = refresh;
    return h('output', null, String(now));
  }
  const view = await mount(h(ClockProvider, { value: clock }, h(Meter, { running: true })));
  assert.equal(shown(view), '1000');
  clock.time = 1_300;
  await tick(249);
  assert.equal(shown(view), '1000', 'nothing before the interval');
  await tick(1);
  assert.equal(shown(view), '1300');

  await view.rerender(h(ClockProvider, { value: clock }, h(Meter, { running: false })));
  clock.time = 5_000;
  await tick(10_000);
  assert.equal(shown(view), '1300', 'a stopped meter does not tick');
  await tabShown();
  assert.equal(shown(view), '5000', 'a tab shown again rereads the clock');

  clock.time = 6_500;
  let at;
  await act(async () => {
    at = probe.refresh();
  });
  assert.equal(at, 6_500);
  assert.equal(shown(view), '6500', 'the press and the render agree');
  await view.unmount();
});

test('useNow follows the interval it is given and stops listening when unmounted', async (t) => {
  mock.timers.enable({ apis: ['setInterval'] });
  t.after(() => mock.timers.reset());
  const clock = testClock(0);
  function Board() {
    return h('output', null, String(useNow({ everyMs: 30_000 })));
  }
  const view = await mount(h(ClockProvider, { value: clock }, h(Board)));
  clock.time = 29_000;
  await tick(29_999);
  assert.equal(shown(view), '0');
  await tick(1);
  assert.equal(shown(view), '29000');
  await view.unmount();
  clock.time = 90_000;
  await tick(60_000);
  await tabShown();
});

test('everyMs "frame" rereads on each animation frame while running, and cancels the next one', async (t) => {
  const frames = new Map();
  let next = 0;
  globalThis.requestAnimationFrame = (callback) => {
    next += 1;
    frames.set(next, callback);
    return next;
  };
  globalThis.cancelAnimationFrame = (id) => frames.delete(id);
  t.after(() => {
    delete globalThis.requestAnimationFrame;
    delete globalThis.cancelAnimationFrame;
  });
  const runFrame = () =>
    act(async () => {
      const pending = [...frames.entries()];
      frames.clear();
      for (const [, callback] of pending) callback();
    });
  const clock = testClock(100);
  function Preview({ running }) {
    return h('output', null, String(useNow({ everyMs: 'frame', running })));
  }
  const view = await mount(h(ClockProvider, { value: clock }, h(Preview, { running: true })));
  clock.time = 116;
  await runFrame();
  assert.equal(shown(view), '116');
  assert.equal(frames.size, 1, 'each frame asks for the next');
  await view.rerender(h(ClockProvider, { value: clock }, h(Preview, { running: false })));
  assert.equal(frames.size, 0, 'stopping cancels the pending frame');
  await view.unmount();
});

/** Sets the time-zone preference for the tree. */
function Zone({ zone, children }) {
  const { setPreference } = usePreferences();
  useLayoutEffect(() => setPreference('timeZone', zone), [zone, setPreference]);
  return children;
}

test('useToday is the day in the person’s zone, moving on at midnight and with the zone setting', async (t) => {
  mock.timers.enable({ apis: ['setInterval'] });
  t.after(() => mock.timers.reset());
  // 23:59 on 21 October in Shanghai (UTC+8) is 15:59 UTC.
  const clock = testClock(Date.UTC(2026, 9, 21, 15, 59));
  function Today() {
    return h('output', null, useToday());
  }
  const tree = (zone) => h(ClockProvider, { value: clock }, h(Zone, { zone }, h(Today)));
  const view = await mount(tree('Asia/Shanghai'));
  assert.equal(shown(view), '2026-10-21');
  clock.time += 2 * 60_000;
  await tick(60_000);
  assert.equal(shown(view), '2026-10-22', 'a page left open past midnight moves on');
  await view.rerender(tree('UTC'));
  assert.equal(shown(view), '2026-10-21', 'a changed zone moves "today" at once');
  clock.time = Date.UTC(2026, 9, 22, 0, 5);
  await tabShown();
  assert.equal(shown(view), '2026-10-22', 'a tab shown again rereads the day');
  await view.unmount();
});
