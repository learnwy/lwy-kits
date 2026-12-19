import type { preferenceChoices } from './preferences';

export type AppearanceMode = 'system' | 'light' | 'dark';
export type Palette = (typeof preferenceChoices.palette)[number];
export type WorkspaceLayout = 'workspace' | 'focus';
export type Language = 'system' | 'en' | 'zh-CN';
/** A concrete locale: `system` resolved against the platform language. */
export type Locale = Exclude<Language, 'system'>;
/** An ISO 3166-1 alpha-2 code of the country dataset, or `system`. */
export type RegionChoice = 'system' | string;
/** An IANA time zone id, or `system`. */
export type TimeZoneChoice = 'system' | string;
/** An ISO 4217 code of the country dataset, or `system` (the region's main currency). */
export type CurrencyChoice = 'system' | string;
export type MeasurementSystem = 'metric' | 'us' | 'imperial';
export type TemperatureUnit = 'celsius' | 'fahrenheit';
export type HourCycle = 'h12' | 'h23';
export type WeekStart = 'monday' | 'sunday' | 'saturday';
export interface Preferences {
  mode: AppearanceMode;
  palette: Palette;
  layout: WorkspaceLayout;
  language: Language;
  region: RegionChoice;
  timeZone: TimeZoneChoice;
  currency: CurrencyChoice;
  measurement: 'system' | MeasurementSystem;
  temperature: 'system' | TemperatureUnit;
  hourCycle: 'system' | HourCycle;
  weekStart: 'system' | WeekStart;
}
/** The person-wide locale preferences beside the language: every page reads them, none sets them. */
export type RegionalPreference =
  | 'region'
  | 'timeZone'
  | 'currency'
  | 'measurement'
  | 'temperature'
  | 'hourCycle'
  | 'weekStart';
/** Presentation a host passes to an embedded document; layout stays the document's own. */
export type PresentationHint = Partial<Omit<Preferences, 'layout'>>;
/** What the platform reports, read once at the page's edge. */
export interface SystemLocale {
  /** The platform language tag (`navigator.language`). */
  language: string;
  /** The platform time zone (`hostTimeZone()`). */
  timeZone: string;
}
/** Every preference resolved to a concrete value: what pages format and compute with. */
export interface LocaleSettings {
  locale: Locale;
  /** The alpha-2 code of the person's country. */
  region: string;
  timeZone: string;
  /** The ISO 4217 code amounts are in. */
  currency: string;
  measurement: MeasurementSystem;
  temperature: TemperatureUnit;
  hourCycle: HourCycle;
  /** The first day of a week row, as `Date#getDay` numbers it (0 Sunday … 6 Saturday). */
  weekStartDay: 0 | 1 | 6;
  /** The region's weekend days, as `Date#getDay` numbers them. */
  weekendDays: readonly number[];
}
