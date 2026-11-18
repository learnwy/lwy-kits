// Mixing two colours the way CSS does (CSS Color 4 §12, CSS Images 4 gradients): premultiplied
// by opacity, in a chosen space, with a hue that is powerless on a grey.
import {
  linearToRgb,
  oklabToOklch,
  oklabToRgb,
  oklchToOklab,
  rgbToOklab,
  srgbToLinear,
} from './color-space';
import { hexToRgb, rgbToHex } from './hex-color';

/** The space two colours blend in (CSS `<color-interpolation-method>`); `srgb` is CSS's default. */
export type MixSpace = 'srgb' | 'srgb-linear' | 'oklab' | 'oklch';
/** Which way round the hue circle an `oklch` blend goes; `shorter` is CSS's default. */
export type HueInterpolation = 'shorter' | 'longer';

/** A `#rrggbb` colour at an opacity, 0–1. */
export interface AlphaColor {
  color: string;
  alpha: number;
}

export interface MixOptions {
  space: MixSpace;
  /** Only for `oklch`. Default `shorter`. */
  hue?: HueInterpolation;
}

type Triple = [number, number, number];

function toSpace(hex: string, space: MixSpace): Triple {
  const { r, g, b } = hexToRgb(hex);
  if (space === 'srgb') return [r / 255, g / 255, b / 255];
  if (space === 'srgb-linear')
    return [srgbToLinear(r / 255), srgbToLinear(g / 255), srgbToLinear(b / 255)];
  const lab = rgbToOklab({ r, g, b });
  if (space === 'oklab') return [lab.l, lab.a, lab.b];
  const lch = oklabToOklch(lab);
  return [lch.l, lch.c, lch.h];
}

function fromSpace([x, y, z]: Triple, space: MixSpace): string {
  if (space === 'srgb')
    return rgbToHex(linearToRgb({ r: srgbToLinear(x), g: srgbToLinear(y), b: srgbToLinear(z) }));
  if (space === 'srgb-linear') return rgbToHex(linearToRgb({ r: x, g: y, b: z }));
  const lab = space === 'oklab' ? { l: x, a: y, b: z } : oklchToOklab({ l: x, c: y, h: z });
  return rgbToHex(oklabToRgb(lab));
}

/** The two hues to blend linearly; a missing (grey) hue takes the other colour's. */
function hueEnds(from: number, to: number, hue: HueInterpolation): [number, number] {
  if (Number.isNaN(from) && Number.isNaN(to)) return [0, 0];
  if (Number.isNaN(from)) return [to, to];
  if (Number.isNaN(to)) return [from, from];
  const diff = to - from;
  if (hue === 'shorter') {
    if (diff > 180) return [from + 360, to];
    if (diff < -180) return [from, to + 360];
    return [from, to];
  }
  if (diff > 0 && diff < 180) return [from + 360, to];
  if (diff > -180 && diff <= 0) return [from, to + 360];
  return [from, to];
}

/**
 * The colour `amount` (0–1) of the way from `from` to `to`, as CSS `color-mix()` and gradients
 * blend it: both colours in `space`, premultiplied by their opacity (the hue never is), blended
 * linearly, then divided by the blended opacity. So a transparent colour lends its opacity but not
 * its colour: transparent black to white is white at 50% opacity halfway, not grey. Matches a
 * browser up to 8-bit rounding, except that a result outside sRGB is clipped, not gamut-mapped.
 */
export function mixColors(
  from: AlphaColor,
  to: AlphaColor,
  amount: number,
  { space, hue = 'shorter' }: MixOptions,
): AlphaColor {
  const a = toSpace(from.color, space);
  const b = toSpace(to.color, space);
  const at = (x: number, y: number) => x + (y - x) * amount;
  const alpha = at(from.alpha, to.alpha);
  const polar = space === 'oklch';
  const [hueA, hueB] = polar ? hueEnds(a[2], b[2], hue) : [0, 0];
  const blended = [0, 1, 2].map((index) => {
    if (polar && index === 2) return at(hueA, hueB) % 360;
    // Fully transparent at this point: nothing to divide by, so the plain blend stands in.
    if (alpha === 0) return at(a[index], b[index]);
    return at(a[index] * from.alpha, b[index] * to.alpha) / alpha;
  }) as Triple;
  return { color: fromSpace(blended, space), alpha };
}
