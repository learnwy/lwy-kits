import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { hostTimeZone, preferenceDefaults, resolveLocaleSettings } from '@learnwy/presentation';
import { load, mount } from '#tests/support/dom.mjs';

// The kit's time wording: relative phrases and zoned instants from an injected clock and locale,
// and RelativeTime, which shows the phrase with the absolute time in its title.
const { formatInstant, formatRelative, instantMs } = await load('/src/time/index.ts');
const { RelativeTime } = await load('/src/components/relative-time/index.ts');
const { ClockProvider } = await load('/src/hooks/use-clock/index.ts');

const NOW = Date.UTC(2026, 9, 17, 9, 5, 0);
const MINUTE = 60_000;

test('formatRelative picks the largest whole unit, past and future, in the given locale', () => {
  assert.equal(formatRelative(NOW - 20_000, NOW, 'en'), 'now');
  assert.equal(formatRelative(NOW - 3 * MINUTE, NOW, 'en'), '3 minutes ago');
  assert.equal(formatRelative(NOW - 5 * 60 * MINUTE, NOW, 'en'), '5 hours ago');
  assert.equal(formatRelative(NOW + 2 * 24 * 60 * MINUTE, NOW, 'en'), 'in 2 days');
  assert.equal(formatRelative(NOW - 24 * 60 * MINUTE, NOW, 'en'), 'yesterday');
  // The locale is the one passed in: Chinese wording, compared with Intl's own (the audit keeps
  // CJK text out of sources).
  const zh = new Intl.RelativeTimeFormat('zh-CN', { numeric: 'auto' }).format(-3, 'minute');
  assert.equal(formatRelative(NOW - 3 * MINUTE, NOW, 'zh-CN'), zh);
  assert.notEqual(zh, '3 minutes ago');
});

test('every instant form reads the same time; an unparsable one formats as nothing', () => {
  const iso = new Date(NOW).toISOString();
  assert.equal(instantMs(iso), NOW);
  assert.equal(instantMs(new Date(NOW)), NOW);
  assert.equal(formatRelative(iso, NOW + MINUTE, 'en'), '1 minute ago');
  assert.equal(formatRelative('not a time', NOW, 'en'), '');
  assert.equal(formatInstant('not a time', 'en'), '');
});

test('formatInstant names the zone it shows the time in', () => {
  assert.equal(formatInstant(NOW, 'en', { zone: 'UTC' }), 'Oct 17, 2026, 9:05 AM UTC');
  const shanghai = formatInstant(NOW, 'en', { zone: 'Asia/Shanghai' });
  assert.match(shanghai, /5:05\s?PM GMT\+8$/);
  assert.match(formatInstant(NOW, 'en', { zone: 'UTC', seconds: true }), /9:05:00/);
});

test('RelativeTime shows the phrase from the injected clock with the zoned instant as title', async () => {
  const clock = { now: () => NOW };
  const view = await mount(
    h(ClockProvider, { value: clock }, h(RelativeTime, { value: NOW - 3 * MINUTE, zone: 'UTC' })),
  );
  const time = view.container.querySelector('time');
  assert.equal(time.textContent, '3 minutes ago');
  assert.equal(time.getAttribute('dateTime'), new Date(NOW - 3 * MINUTE).toISOString());
  // The title follows the global clock preference; under `system` that is this platform's
  // country's clock, so the expectation resolves it the same way.
  const { hourCycle } = resolveLocaleSettings(preferenceDefaults, 'en', {
    language: navigator.language,
    timeZone: hostTimeZone(),
  });
  assert.equal(
    time.title,
    hourCycle === 'h12' ? 'Oct 17, 2026, 9:02 AM UTC' : 'Oct 17, 2026, 09:02 UTC',
  );
  await view.unmount();

  const raw = await mount(h(RelativeTime, { value: 'someday' }));
  assert.equal(
    raw.container.querySelector('time'),
    null,
    'no machine time for an unparsable value',
  );
  assert.equal(raw.container.textContent, 'someday');
  await raw.unmount();
});
