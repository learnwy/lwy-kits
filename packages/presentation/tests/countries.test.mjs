import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  countries,
  countryName,
  countryOfZone,
  countrySources,
  findCountry,
  isCountryCode,
} from '@learnwy/presentation/countries';

const supported = (key) => {
  try {
    return new Set(Intl.supportedValuesOf(key));
  } catch {
    return undefined;
  }
};

/** The runtime's canonical spelling of a zone (`Asia/Kolkata` may read `Asia/Calcutta`). */
const canonicalZone = (zone) =>
  new Intl.DateTimeFormat('en', { timeZone: zone }).resolvedOptions().timeZone;

const whole = (source) => new RegExp(`^(?:${source})$`, 'u');

test('every ISO 3166-1 code once, with unique alpha-3 and numeric codes', () => {
  // Both alphabetical ends and the countries the kit's patterns cover: a truncated or emptied
  // table loses one of them. The total follows ISO 3166-1 and is not pinned.
  for (const code of ['AD', 'CN', 'DE', 'GB', 'JP', 'US', 'ZW']) {
    assert.ok(isCountryCode(code), code);
  }
  for (const field of ['alpha2', 'alpha3', 'numeric']) {
    const values = countries.map((c) => c[field]);
    assert.equal(new Set(values).size, values.length, field);
  }
  const sorted = countries.map((c) => c.alpha2);
  assert.deepEqual(sorted, [...sorted].sort());
  assert.ok(countries.every((c) => /^[A-Z]{2}$/.test(c.alpha2) && /^\d{3}$/.test(c.numeric)));
  const zones = countries.flatMap((c) => c.timeZones);
  assert.equal(new Set(zones).size, zones.length, 'each zone belongs to one country');
});

test('every zone is one the runtime knows (Intl.supportedValuesOf where available)', () => {
  const zones = supported('timeZone');
  for (const country of countries) {
    for (const zone of country.timeZones) {
      const canonical = canonicalZone(zone);
      if (zones) assert.ok(zones.has(canonical) || zones.has(zone), `${country.alpha2} ${zone}`);
    }
  }
});

test('every currency is an ISO 4217 code the runtime formats', () => {
  const currencies = supported('currency');
  for (const country of countries) {
    for (const code of country.currencies) {
      assert.match(code, /^[A-Z]{3}$/);
      assert.doesNotThrow(() => new Intl.NumberFormat('en', { style: 'currency', currency: code }));
      if (currencies && !currencies.has(code)) {
        // A currency newer than the runtime's ICU (XCG, ZWG) still formats by its code.
        assert.ok(['XCG', 'ZWG'].includes(code), `${country.alpha2} ${code}`);
      }
    }
  }
});

test('names come from Intl.DisplayNames, not the dataset', () => {
  assert.equal(countryName('US', 'en'), 'United States');
  assert.match(countryName('JP', 'zh-CN'), /^\p{Script=Han}+$/u);
  const names = new Intl.DisplayNames(['en'], { type: 'region', fallback: 'none' });
  for (const country of countries) assert.ok(names.of(country.alpha2), country.alpha2);
  assert.ok(countries.every((c) => !('name' in c)));
});

test('lookups by code and by zone', () => {
  assert.equal(findCountry('cn')?.alpha3, 'CHN');
  assert.equal(findCountry('XX'), undefined);
  assert.ok(isCountryCode('DE'));
  assert.ok(!isCountryCode('de'));
  assert.equal(countryOfZone('America/Los_Angeles')?.alpha2, 'US');
  assert.equal(countryOfZone('Asia/Kolkata')?.alpha2, 'IN');
  assert.equal(countryOfZone('Etc/UTC'), undefined);
});

test('phone and postal patterns match their own examples for the five named countries', () => {
  const covered = countries.filter((c) => c.phone || c.postal || c.dateOrder);
  assert.deepEqual(covered.map((c) => c.alpha2).sort(), ['CN', 'DE', 'GB', 'JP', 'US']);
  for (const { alpha2, phone, postal } of covered) {
    assert.ok(whole(phone.mobilePattern).test(phone.mobileExample), `${alpha2} mobile`);
    assert.ok(phone.mobileLengths.includes(phone.mobileExample.length), `${alpha2} length`);
    for (const example of postal.examples) {
      assert.ok(whole(postal.pattern).test(example), `${alpha2} postal ${example}`);
    }
    assert.match(postal.lookup, /^https?:\/\//);
  }
  assert.ok(!whole(findCountry('CN').phone.mobilePattern).test('12345678901'));
  assert.ok(!whole(findCountry('DE').postal.pattern).test('1234'));
});

test('the date order agrees with the runtime CLDR short date of each main locale', () => {
  const order = (locale) =>
    new Intl.DateTimeFormat(locale, { dateStyle: 'short' })
      .formatToParts(Date.UTC(2026, 9, 16))
      .filter((part) => ['day', 'month', 'year'].includes(part.type))
      .map((part) => part.type[0].toUpperCase())
      .join('');
  const locales = { CN: 'zh-CN', JP: 'ja-JP', US: 'en-US', GB: 'en-GB', DE: 'de-DE' };
  for (const [code, locale] of Object.entries(locales)) {
    assert.equal(findCountry(code).dateOrder, order(locale), code);
  }
});

test('every field names its pinned source', () => {
  const ids = countrySources.map(([id]) => id);
  assert.deepEqual(ids, [
    'iso3166',
    'cldr',
    'tz',
    'libphonenumber',
    'libaddressinput',
    'cldr-dates',
  ]);
  assert.ok(countrySources.every(([, release, url]) => release && url.startsWith('https://')));
});
