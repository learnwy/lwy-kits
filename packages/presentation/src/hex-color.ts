// Hex colours as a page reads and writes them: parsing what a person types, channels, mixing,
// WCAG luminance, and the CSS text for a colour at an opacity. The kit's `ColorInput` validates
// with `parseHex`.

/** A colour's sRGB channels, each 0–255. */
export interface Rgb {
  r: number;
  g: number;
  b: number;
}

const SHORT = /^#?([0-9a-f])([0-9a-f])([0-9a-f])$/i;
const LONG = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i;

/**
 * The `#rrggbb` (lowercase) a typed hex colour denotes: `#rgb` or `#rrggbb`, with or without the
 * `#`, surrounding spaces ignored. `null` for anything else (alpha travels separately).
 */
export function parseHex(text: string): string | null {
  const trimmed = text.trim();
  const short = SHORT.exec(trimmed);
  if (short)
    return `#${short[1]}${short[1]}${short[2]}${short[2]}${short[3]}${short[3]}`.toLowerCase();
  const long = LONG.exec(trimmed);
  return long ? `#${long[1]}${long[2]}${long[3]}`.toLowerCase() : null;
}

/** The channels of a `#rrggbb` colour (as `parseHex` returns), each 0–255. */
export function hexToRgb(hex: string): Rgb {
  const value = Number.parseInt(hex.slice(1), 16);
  return { r: (value >> 16) & 255, g: (value >> 8) & 255, b: value & 255 };
}

const channel = (value: number) =>
  Math.round(Math.min(255, Math.max(0, value)))
    .toString(16)
    .padStart(2, '0');

/** The `#rrggbb` of channels, each rounded and clamped to 0–255. */
export function rgbToHex({ r, g, b }: Rgb): string {
  return `#${channel(r)}${channel(g)}${channel(b)}`;
}

/** The colour `amount` (0–1) of the way from `from` to `to`, mixed per sRGB channel. */
export function mixHex(from: string, to: string, amount: number): string {
  const a = hexToRgb(from);
  const b = hexToRgb(to);
  const at = (x: number, y: number) => x + (y - x) * amount;
  return rgbToHex({ r: at(a.r, b.r), g: at(a.g, b.g), b: at(a.b, b.b) });
}

const linear = (value: number) => {
  const c = value / 255;
  return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
};

/** WCAG 2 relative luminance of a `#rrggbb` colour, 0 (black) to 1 (white). */
export function relativeLuminance(hex: string): number {
  const { r, g, b } = hexToRgb(hex);
  return 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
}

/**
 * Whether dark or light text reads better on `hex`: the one with the higher WCAG contrast ratio
 * against black (luminance 0) or white (luminance 1).
 */
export function readableText(hex: string): 'dark' | 'light' {
  const l = relativeLuminance(hex);
  return (l + 0.05) / 0.05 >= 1.05 / (l + 0.05) ? 'dark' : 'light';
}

/** Rounds to at most `digits` decimals, dropping trailing zeros and `-0` (`0.50` → `0.5`). */
export function trimNumber(value: number, digits = 2): string {
  const factor = 10 ** digits;
  const rounded = Math.round(value * factor) / factor;
  return String(Object.is(rounded, -0) ? 0 : rounded);
}

/**
 * The CSS colour for a hex colour at an opacity (0–1, clamped): the hex itself when opaque,
 * otherwise `rgba(r, g, b, a)`, the form every browser has read for the longest.
 */
export function colorText(hex: string, alpha: number): string {
  const opacity = Math.min(1, Math.max(0, alpha));
  if (opacity >= 1) return hex;
  const { r, g, b } = hexToRgb(hex);
  return `rgba(${r}, ${g}, ${b}, ${trimNumber(opacity, 3)})`;
}
