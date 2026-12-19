// Country reference data for every lwy web surface: ISO 3166-1 codes, calling codes, IANA time
// zones, ISO 4217 currencies, and, for the countries a cited source covers, the written date
// order, the national mobile number format, and the postal code pattern. The table is
// generated from lwy-design's design/countries.json (`countries.generated.ts`); names are never
// stored, they come from the runtime's `Intl.DisplayNames` in the reader's language.
import {
  type Country,
  type CountryCode,
  type CountryPhone,
  type CountryPostal,
  type DateOrder,
  type MobileNationalForm,
  countries,
  countrySources,
} from '#presentation/countries.generated';

// The generated table stays at the package source root; re-export its bindings locally (an alias
// re-export is banned by the no-parent-import rule, and a `..` specifier is too).
export {
  countries,
  countrySources,
  type Country,
  type CountryCode,
  type CountryPhone,
  type CountryPostal,
  type DateOrder,
  type MobileNationalForm,
};

const byCode: ReadonlyMap<string, Country> = new Map(countries.map((c) => [c.alpha2, c]));

/** The country with an alpha-2 code (any case), or undefined for a code the dataset lacks. */
export function findCountry(code: string): Country | undefined {
  return byCode.get(code.toUpperCase());
}

/** Whether a string is an alpha-2 code of the dataset. */
export function isCountryCode(code: string): code is CountryCode {
  return byCode.has(code);
}

const regionNames = new Map<string, Intl.DisplayNames>();

/**
 * The country's name in `locale` (a BCP 47 tag such as `en` or `zh-CN`), from the runtime's
 * CLDR data; the code itself when the runtime has no name for it.
 */
export function countryName(code: CountryCode, locale: string): string {
  let names = regionNames.get(locale);
  if (names === undefined) {
    names = new Intl.DisplayNames([locale], { type: 'region' });
    regionNames.set(locale, names);
  }
  return names.of(code) ?? code;
}

/** The country whose zone list includes `zone` (zone.tab gives each zone one country). */
export function countryOfZone(zone: string): Country | undefined {
  return countries.find((c) => c.timeZones.includes(zone));
}
