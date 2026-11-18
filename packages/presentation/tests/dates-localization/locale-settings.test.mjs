import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  preferenceDefaults,
  regionWeekend,
  resolveLocaleSettings,
  systemRegion,
} from '@learnwy/presentation';

test('each country has its own weekend days', () => {
  assert.deepEqual([...regionWeekend('DE')].sort(), [0, 6]);
  // Friday–Saturday where CLDR has it.
  assert.deepEqual([...regionWeekend('SA')].sort(), [5, 6]);
});

const china = { language: 'en-US', timeZone: 'Asia/Shanghai' };

test('the country under system comes from the platform zone, then the language, then the US', () => {
  assert.equal(systemRegion(china), 'CN');
  assert.equal(systemRegion({ language: 'de-DE', timeZone: 'UTC' }), 'DE');
  assert.equal(systemRegion({ language: 'en', timeZone: 'UTC' }), 'US');
  assert.equal(systemRegion({ language: 'not a tag', timeZone: 'Nowhere/None' }), 'US');
});

test('system resolves each setting from the platform and the country', () => {
  const settings = resolveLocaleSettings(preferenceDefaults, 'en', china);
  assert.equal(settings.region, 'CN');
  assert.equal(settings.timeZone, 'Asia/Shanghai');
  assert.equal(settings.currency, 'CNY');
  assert.equal(settings.measurement, 'metric');
  assert.equal(settings.temperature, 'celsius');
  assert.equal(settings.weekStartDay, 1);
  assert.deepEqual(settings.weekendDays, [6, 0]);
});

test('a chosen country brings its own currency, units, scale, clock, and first day', () => {
  const us = resolveLocaleSettings({ ...preferenceDefaults, region: 'US' }, 'en', china);
  assert.equal(us.currency, 'USD');
  assert.equal(us.measurement, 'us');
  assert.equal(us.temperature, 'fahrenheit');
  assert.equal(us.hourCycle, 'h12');
  assert.equal(us.weekStartDay, 0);
  // The zone stays the platform's: a country does not move the clock.
  assert.equal(us.timeZone, 'Asia/Shanghai');
});

test('an explicit choice wins over what the country implies', () => {
  const settings = resolveLocaleSettings(
    {
      ...preferenceDefaults,
      region: 'US',
      timeZone: 'Europe/London',
      currency: 'EUR',
      measurement: 'metric',
      temperature: 'celsius',
      hourCycle: 'h23',
      weekStart: 'monday',
    },
    'zh-CN',
    china,
  );
  assert.deepEqual(
    {
      locale: settings.locale,
      timeZone: settings.timeZone,
      currency: settings.currency,
      measurement: settings.measurement,
      temperature: settings.temperature,
      hourCycle: settings.hourCycle,
      weekStartDay: settings.weekStartDay,
    },
    {
      locale: 'zh-CN',
      timeZone: 'Europe/London',
      currency: 'EUR',
      measurement: 'metric',
      temperature: 'celsius',
      hourCycle: 'h23',
      weekStartDay: 1,
    },
  );
});
