import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  embeddedPath,
  parsePresentationHint,
  preferenceChoices,
  resolveLocale,
} from '@learnwy/presentation';

test('the receiver reads only embedded documents and ignores unknown values individually', () => {
  assert.equal(parsePresentationHint('?mode=dark&palette=tide'), null);
  assert.equal(parsePresentationHint('?embedded=true&mode=dark'), null);
  assert.deepEqual(parsePresentationHint('?embedded=1'), {});
  assert.deepEqual(
    parsePresentationHint('?embedded=1&mode=dusk&palette=plum&lang=fr&layout=focus&token=x'),
    { palette: 'plum' },
  );
  assert.deepEqual(parsePresentationHint('embedded=1&mode=light&lang=en'), {
    mode: 'light',
    language: 'en',
  });
});

test('the vocabulary is the closed set every host and receiver validates against', () => {
  assert.deepEqual(preferenceChoices.mode, ['system', 'light', 'dark']);
  assert.deepEqual(preferenceChoices.palette, ['cobalt', 'tide', 'slate', 'plum']);
  assert.deepEqual(preferenceChoices.layout, ['workspace', 'focus']);
  assert.deepEqual(preferenceChoices.language, ['system', 'en', 'zh-CN']);
  assert.deepEqual(preferenceChoices.measurement, ['system', 'metric', 'us', 'imperial']);
  assert.deepEqual(preferenceChoices.temperature, ['system', 'celsius', 'fahrenheit']);
  assert.deepEqual(preferenceChoices.hourCycle, ['system', 'h12', 'h23']);
  assert.deepEqual(preferenceChoices.weekStart, ['system', 'monday', 'sunday', 'saturday']);
  // Data-backed choices: `system` first, then the dataset's codes and zones.
  for (const name of ['region', 'timeZone', 'currency']) {
    assert.equal(preferenceChoices[name][0], 'system');
  }
  for (const value of ['CN', 'US', 'GB', 'DE', 'JP'])
    assert.ok(preferenceChoices.region.includes(value));
  for (const value of ['Asia/Shanghai', 'America/New_York', 'UTC']) {
    assert.ok(preferenceChoices.timeZone.includes(value));
  }
  for (const value of ['CNY', 'USD', 'EUR', 'JPY'])
    assert.ok(preferenceChoices.currency.includes(value));
  for (const language of preferenceChoices.language) {
    assert.deepEqual(parsePresentationHint(`?embedded=1&lang=${language}`), { language });
  }
});

test('the regional preferences round-trip through the embedded hint and reject foreign values', () => {
  const hint = {
    language: 'zh-CN',
    region: 'DE',
    timeZone: 'Europe/Berlin',
    currency: 'EUR',
    measurement: 'metric',
    temperature: 'celsius',
    hourCycle: 'h23',
    weekStart: 'monday',
  };
  assert.deepEqual(
    parsePresentationHint(new URL(embeddedPath('/x', hint), 'http://h').search),
    hint,
  );
  assert.deepEqual(
    parsePresentationHint('?embedded=1&region=XX&tz=Mars/Base&currency=ABC&units=furlong&hour=h99'),
    {},
  );
});

test('a system language resolves against the platform language', () => {
  assert.equal(resolveLocale('system', 'zh-Hans-CN'), 'zh-CN');
  assert.equal(resolveLocale('system', 'zh'), 'zh-CN');
  assert.equal(resolveLocale('system', 'zhx'), 'en');
  assert.equal(resolveLocale('zh-CN', 'en-US'), 'zh-CN');
});
