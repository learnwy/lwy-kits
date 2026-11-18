// CSS colour text a person types or pastes: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`/
// `rgba()`, and `hsl()`/`hsla()` in the comma or the space/slash syntax, with percentages and hue
// units (CSS Color 4). Out-of-range channels are refused rather than clamped, and every refusal
// is a code the page words through its own catalog.
import { hslToRgb } from './color-space';
import type { HexCase } from '#presentation/numbers/bytes';

/** sRGB channels 0–255 (fractions kept) and an opacity 0–1. */
export interface RgbaColor {
  r: number;
  g: number;
  b: number;
  alpha: number;
}

/**
 * Why colour text was refused: `unknown-form` (not hex, `rgb()`, or `hsl()`), `hex-digits` (not 3,
 * 4, 6, or 8 hex digits), `mixed-syntax` (commas with a slash), `channel-count` (not three
 * channels and an optional alpha), `not-a-number`, `out-of-range` (a channel beyond its limit),
 * `hsl-needs-percent` (HSL saturation or lightness without `%`), `hue-out-of-range` (a hue too
 * large to reduce).
 */
export type CssColorError =
  | 'unknown-form'
  | 'hex-digits'
  | 'mixed-syntax'
  | 'channel-count'
  | 'not-a-number'
  | 'out-of-range'
  | 'hsl-needs-percent'
  | 'hue-out-of-range';

export type CssColorParse = { ok: true; color: RgbaColor } | { ok: false; error: CssColorError };

/** Thrown inside the parser and turned into its result; never escapes `parseCssColor`. */
class Refusal {
  readonly error: CssColorError;
  constructor(error: CssColorError) {
    this.error = error;
  }
}

const NUMBER = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$/i;

function numberValue(text: string): number {
  const value = Number(text);
  if (!NUMBER.test(text) || !Number.isFinite(value)) throw new Refusal('not-a-number');
  return value;
}

/** A channel as a number in [0, `maximum`]; a percentage is of `maximum`. */
function channel(text: string, maximum: number, percent: 'any' | 'required' = 'any'): number {
  const isPercent = text.endsWith('%');
  if (percent === 'required' && !isPercent) throw new Refusal('hsl-needs-percent');
  const value = numberValue(isPercent ? text.slice(0, -1) : text);
  const limit = isPercent ? 100 : maximum;
  if (value < 0 || value > limit) throw new Refusal('out-of-range');
  // A percentage of 100 is the number itself: `value * 100 / 100` can move it by an ulp, and
  // `hsl()` text written from `displayHsl` would then read back into a neighbouring byte.
  return isPercent && maximum !== 100 ? (value * maximum) / 100 : value;
}

const HUE_UNITS: Readonly<Record<string, number>> = {
  deg: 1,
  grad: 0.9,
  rad: 180 / Math.PI,
  turn: 360,
};

/** A hue in degrees, wrapped into [0, 360); a bare number is degrees. */
function hueValue(text: string): number {
  const match = /^(.*?)(deg|grad|rad|turn)?$/i.exec(text);
  const value = numberValue(match?.[1] ?? text);
  const degrees = value * (HUE_UNITS[(match?.[2] ?? 'deg').toLowerCase()] ?? 1);
  if (!Number.isFinite(degrees)) throw new Refusal('hue-out-of-range');
  return ((degrees % 360) + 360) % 360;
}

/** The channel texts of a functional colour's body, in either syntax. */
function functionalChannels(body: string): string[] {
  if (body.includes(',')) {
    if (body.includes('/')) throw new Refusal('mixed-syntax');
    const values = body.split(',').map((part) => part.trim());
    if (values.some((value) => !value || /\s/.test(value))) throw new Refusal('channel-count');
    return values;
  }
  const sections = body.trim().split('/');
  if (sections.length > 2) throw new Refusal('channel-count');
  const values = sections[0].trim().split(/\s+/);
  if (values.length !== 3) throw new Refusal('channel-count');
  if (sections.length === 2) values.push(sections[1].trim());
  return values;
}

function parseHexColor(digits: string): RgbaColor {
  if (!/^(?:[\da-f]{3}|[\da-f]{4}|[\da-f]{6}|[\da-f]{8})$/i.test(digits))
    throw new Refusal('hex-digits');
  const full = digits.length <= 4 ? [...digits].map((digit) => digit + digit).join('') : digits;
  const byte = (offset: number) => Number.parseInt(full.slice(offset, offset + 2), 16);
  return { r: byte(0), g: byte(2), b: byte(4), alpha: full.length === 8 ? byte(6) / 255 : 1 };
}

function parseFunctional(name: string, body: string): RgbaColor {
  const parts = functionalChannels(body);
  if (parts.length < 3 || parts.length > 4) throw new Refusal('channel-count');
  const alpha = parts.length === 4 ? channel(parts[3], 1) : 1;
  if (name.startsWith('rgb')) {
    const [r, g, b] = parts.slice(0, 3).map((part) => channel(part, 255));
    return { r, g, b, alpha };
  }
  const rgb = hslToRgb({
    h: hueValue(parts[0]),
    s: channel(parts[1], 100, 'required'),
    l: channel(parts[2], 100, 'required'),
  });
  return { ...rgb, alpha };
}

/** Parses CSS colour text (surrounding whitespace ignored) into channels and opacity. */
export function parseCssColor(text: string): CssColorParse {
  const input = text.trim();
  try {
    if (input.startsWith('#')) return { ok: true, color: parseHexColor(input.slice(1)) };
    const match = /^(rgba?|hsla?)\(([\s\S]*)\)$/i.exec(input);
    if (!match) return { ok: false, error: 'unknown-form' };
    return { ok: true, color: parseFunctional(match[1].toLowerCase(), match[2]) };
  } catch (refusal) {
    if (refusal instanceof Refusal) return { ok: false, error: refusal.error };
    throw refusal;
  }
}

export interface HexTextOptions {
  /** Default `lower`. */
  case?: HexCase;
}

/**
 * `#rrggbb` for an opaque colour and `#rrggbbaa` otherwise, each channel rounded to a byte:
 * the hex text that parses back to the same bytes.
 */
export function rgbaToHex(
  color: RgbaColor,
  { case: letterCase = 'lower' }: HexTextOptions = {},
): string {
  const byte = (value: number) =>
    Math.round(Math.min(255, Math.max(0, value)))
      .toString(16)
      .padStart(2, '0');
  const alpha = color.alpha >= 1 ? '' : byte(color.alpha * 255);
  const text = `#${byte(color.r)}${byte(color.g)}${byte(color.b)}${alpha}`;
  return letterCase === 'upper' ? text.toUpperCase() : text;
}
