// The person-wide regional preferences beside the language — country, time zone, currency,
// measurement, temperature, clock, and first day of the week — and their resolution. Each has
// a `system` choice; `system` follows the platform (zone, language) or the resolved country
// (currency, units, clock, week), so a page never asks for any of them.
import { countries, countryOfZone, findCountry } from './countries';
import type {
  HourCycle,
  Locale,
  LocaleSettings,
  MeasurementSystem,
  Preferences,
  RegionalPreference,
  SystemLocale,
  TemperatureUnit,
  WeekStart,
} from '#presentation/types';

/** The country codes, sorted. */
export const regionCodes: readonly string[] = countries.map((country) => country.alpha2);

/** Every zone the dataset assigns a country, plus `UTC`, sorted. */
export const timeZoneIds: readonly string[] = [
  ...new Set(['UTC', ...countries.flatMap((country) => country.timeZones)]),
].sort();

/** Every legal-tender currency of the dataset, sorted. */
export const currencyCodes: readonly string[] = [
  ...new Set(countries.flatMap((country) => country.currencies)),
].sort();

export const measurementSystems: readonly MeasurementSystem[] = ['metric', 'us', 'imperial'];
export const temperatureUnits: readonly TemperatureUnit[] = ['celsius', 'fahrenheit'];
export const hourCycles: readonly HourCycle[] = ['h12', 'h23'];
export const weekStarts: readonly WeekStart[] = ['monday', 'sunday', 'saturday'];

// The countries whose everyday units are US customary; everywhere else defaults to metric (a
// person in the UK who cooks in pints chooses `imperial`).
const usCustomary = new Set(['US', 'LR', 'MM']);
// The countries and territories whose everyday temperature scale is Fahrenheit.
const fahrenheit = new Set([
  'US',
  'BS',
  'BZ',
  'KY',
  'PW',
  'LR',
  'FM',
  'MH',
  'PR',
  'GU',
  'VI',
  'AS',
  'MP',
]);
const weekStartDays: Readonly<Record<WeekStart, 0 | 1 | 6>> = { sunday: 0, monday: 1, saturday: 6 };
const FALLBACK_REGION = 'US';

/**
 * The person's country under `system`: the country of the platform zone (where they are), else
 * the region subtag of the platform language, else the US.
 */
export function systemRegion(system: SystemLocale): string {
  const fromZone = countryOfZone(system.timeZone)?.alpha2;
  if (fromZone) return fromZone;
  try {
    const subtag = new Intl.Locale(system.language).maximize().region;
    if (subtag && findCountry(subtag)) return subtag.toUpperCase();
  } catch {
    /* A malformed platform tag has no region. */
  }
  return FALLBACK_REGION;
}

interface RegionWeek {
  firstDay: number;
  weekend: number[];
}

// `Intl.Locale#getWeekInfo` (or the older `weekInfo` getter) and `#getHourCycles`/`hourCycles`
// give CLDR's per-country data; a runtime without them gets Monday, Saturday–Sunday, and 24 h.
function regionLocale(region: string): (Intl.Locale & Record<string, unknown>) | null {
  try {
    return new Intl.Locale(`und-${region}`) as Intl.Locale & Record<string, unknown>;
  } catch {
    return null;
  }
}

function regionWeek(region: string): RegionWeek {
  const locale = regionLocale(region);
  const read = locale?.getWeekInfo;
  const info = (typeof read === 'function' ? read.call(locale) : locale?.weekInfo) as
    | RegionWeek
    | undefined;
  return info && Array.isArray(info.weekend) ? info : { firstDay: 1, weekend: [6, 7] };
}

/**
 * A country's weekend days as `Date#getDay` numbers them (0 Sunday … 6 Saturday), from CLDR
 * through `Intl.Locale`; Saturday and Sunday where the runtime has no week data. For a page that
 * compares several countries' days (a meeting planner); the person's own weekend is
 * `LocaleSettings.weekendDays`.
 */
export function regionWeekend(region: string): readonly number[] {
  return regionWeek(region).weekend.map(fromIsoDay);
}

function regionHourCycle(region: string): HourCycle {
  const locale = regionLocale(region);
  const read = locale?.getHourCycles;
  const cycles = (typeof read === 'function' ? read.call(locale) : locale?.hourCycles) as
    | string[]
    | undefined;
  const first = cycles?.[0];
  return first === 'h11' || first === 'h12' ? 'h12' : 'h23';
}

// CLDR numbers days 1 Monday … 7 Sunday; `Date#getDay` 0 Sunday … 6 Saturday.
const fromIsoDay = (day: number) => day % 7;

function weekStartOf(firstDay: number): 0 | 1 | 6 {
  const day = fromIsoDay(firstDay);
  return day === 0 || day === 6 ? day : 1;
}

/** Every preference resolved for `system`, the platform facts a page's entry read once. */
export function resolveLocaleSettings(
  preferences: Pick<Preferences, RegionalPreference>,
  locale: Locale,
  system: SystemLocale,
): LocaleSettings {
  const region = preferences.region === 'system' ? systemRegion(system) : preferences.region;
  const week = regionWeek(region);
  return {
    locale,
    region,
    timeZone: preferences.timeZone === 'system' ? system.timeZone : preferences.timeZone,
    currency:
      preferences.currency === 'system'
        ? (findCountry(region)?.currencies[0] ?? 'USD')
        : preferences.currency,
    measurement:
      preferences.measurement === 'system'
        ? usCustomary.has(region)
          ? 'us'
          : 'metric'
        : preferences.measurement,
    temperature:
      preferences.temperature === 'system'
        ? fahrenheit.has(region)
          ? 'fahrenheit'
          : 'celsius'
        : preferences.temperature,
    hourCycle: preferences.hourCycle === 'system' ? regionHourCycle(region) : preferences.hourCycle,
    weekStartDay:
      preferences.weekStart === 'system'
        ? weekStartOf(week.firstDay)
        : weekStartDays[preferences.weekStart],
    weekendDays: week.weekend.map(fromIsoDay),
  };
}
