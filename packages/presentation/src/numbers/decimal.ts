// Exact decimals as scaled integers: a typed amount such as `12.90` is read digit by digit into
// a whole count of hundredths (1290), never through a floating-point product (0.29 × 100 is
// 28.999…), and written back as plain text with a dot and no grouping, for a field or a CSV cell.

/** How `parseDecimal` reads a typed decimal. */
export interface DecimalReadOptions {
  /** Decimals the text may have (a whole number, at least 0). */
  places: number;
  /**
   * Decimals the result counts in, at least `places` (default `places`): with 3, `1.25` read at
   * 2 places is 1250 thousandths, for a store that keeps every amount at one scale.
   */
  scale?: number;
  /** The most digits before the separator (default 9: far above an amount, well inside 2^53). */
  maxWholeDigits?: number;
  /** The largest result accepted, in the result's units; a larger one is refused. */
  max?: number;
  /**
   * At 0 places, whether `5.` (a separator with nothing after it) reads as 5 (`'accept'`) or is
   * refused (`'reject'`, the default). With decimals, `5.` always reads as 5.
   */
  trailingSeparator?: 'accept' | 'reject';
}

/**
 * Typed text as an exact scaled integer: digits, then optionally `.` or `,` and at most
 * `places` decimals, read digit by digit (`12.9` at 2 places → 1290, `0,05` → 5, `.5` → 50,
 * `980` at 0 places → 980). Surrounding white space is ignored. `undefined` for anything else:
 * an empty text, a sign, an exponent, grouping, too many decimals or whole digits, or a value
 * above `max`.
 */
export function parseDecimal(text: string, options: DecimalReadOptions): number | undefined {
  const places = Math.max(0, Math.trunc(options.places));
  const scale = Math.max(places, Math.trunc(options.scale ?? places));
  const whole = Math.max(1, Math.trunc(options.maxWholeDigits ?? 9));
  const pattern =
    places === 0 && options.trailingSeparator !== 'accept'
      ? new RegExp(`^(\\d{1,${whole}})()$`)
      : new RegExp(`^(\\d{0,${whole}})(?:[.,](\\d{0,${places}}))?$`);
  const match = pattern.exec(text.trim());
  if (!match) return undefined;
  const [, integer, fraction = ''] = match;
  if (integer === '' && fraction === '') return undefined;
  const value = Number(integer || '0') * 10 ** scale + Number(fraction.padEnd(scale, '0') || '0');
  return options.max !== undefined && value > options.max ? undefined : value;
}

/** How `decimalText` writes a scaled integer. */
export interface DecimalTextOptions {
  /** `'none'` (default) keeps every decimal; `'zeros'` drops trailing zeros. */
  trim?: 'none' | 'zeros';
  /** With `trim: 'zeros'`, the fewest decimals kept (default 0). */
  minPlaces?: number;
}

/**
 * A scaled integer (`places` decimals) as plain text with a dot, no grouping, and a leading `-`
 * when negative: `-123405` at 2 → `-1234.05`, `1234` at 0 → `1234`. With `trim: 'zeros'` the
 * trailing zeros go (`6170` at 4 → `0.617`, `3120000` at 3 → `3120`), down to `minPlaces`.
 */
export function decimalText(
  scaled: number,
  places: number,
  options: DecimalTextOptions = {},
): string {
  const digits = Math.max(0, Math.trunc(places));
  const sign = scaled < 0 ? '-' : '';
  const magnitude = Math.abs(scaled);
  const unit = 10 ** digits;
  const integer = Math.floor(magnitude / unit);
  let fraction = digits === 0 ? '' : String(magnitude % unit).padStart(digits, '0');
  if (options.trim === 'zeros') {
    const keep = Math.min(digits, Math.max(0, Math.trunc(options.minPlaces ?? 0)));
    let end = fraction.length;
    while (end > keep && fraction[end - 1] === '0') end -= 1;
    fraction = fraction.slice(0, end);
  }
  return fraction === '' ? `${sign}${integer}` : `${sign}${integer}.${fraction}`;
}

/** The placeholder of an amount field with `places` decimals: `0`, `0.00`. */
export function decimalPlaceholder(places: number): string {
  const digits = Math.max(0, Math.trunc(places));
  return digits > 0 ? `0.${'0'.repeat(digits)}` : '0';
}
