// Colour spaces a page converts between: the sRGB transfer function, HSL, and OKLab and OKLCh
// (Björn Ottosson, "A perceptual color space for image processing"). Channels in sRGB are 0–255
// with fractions allowed; rounding to bytes is the caller's choice (`rgbToHex` rounds).

/** A colour's sRGB channels, each 0–255. */
export interface Rgb {
  r: number;
  g: number;
  b: number;
}

/** An sRGB channel (0–1, gamma-encoded) in linear light. */
export function srgbToLinear(channel: number): number {
  return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
}

/** A linear-light channel (0–1) gamma-encoded for sRGB. */
export function linearToSrgb(channel: number): number {
  return channel <= 0.0031308 ? 12.92 * channel : 1.055 * channel ** (1 / 2.4) - 0.055;
}

/** Linear-light channels (0–1, `Rgb`'s fields) as sRGB channels (0–255), clipped to the gamut. */
export function linearToRgb({ r, g, b }: Rgb): Rgb {
  const encode = (c: number) => Math.min(1, Math.max(0, linearToSrgb(c))) * 255;
  return { r: encode(r), g: encode(g), b: encode(b) };
}

/** Hue in degrees [0, 360); saturation and lightness 0–100, as CSS `hsl()` writes them. */
export interface Hsl {
  h: number;
  s: number;
  l: number;
}

/** The HSL of sRGB channels. A grey has hue and saturation 0. */
export function rgbToHsl({ r, g, b }: Rgb): Hsl {
  const [red, green, blue] = [r / 255, g / 255, b / 255];
  const max = Math.max(red, green, blue);
  const min = Math.min(red, green, blue);
  const delta = max - min;
  const lightness = (max + min) / 2;
  if (delta === 0) return { h: 0, s: 0, l: lightness * 100 };
  const sector =
    max === red
      ? ((green - blue) / delta) % 6
      : max === green
        ? (blue - red) / delta + 2
        : (red - green) / delta + 4;
  const range = lightness <= 0.5 ? max + min : 2 - max - min;
  return { h: (sector * 60 + 360) % 360, s: (delta / range) * 100, l: lightness * 100 };
}

/** The sRGB channels (unrounded) of an HSL colour; any hue wraps into [0, 360). */
export function hslToRgb({ h, s, l }: Hsl): Rgb {
  const hue = ((h % 360) + 360) % 360;
  const [saturation, lightness] = [s / 100, l / 100];
  const chroma = 2 * Math.min(lightness, 1 - lightness) * saturation;
  const second = chroma * (1 - Math.abs(((hue / 60) % 2) - 1));
  const sectors: [number, number, number][] = [
    [chroma, second, 0],
    [second, chroma, 0],
    [0, chroma, second],
    [0, second, chroma],
    [second, 0, chroma],
    [chroma, 0, second],
  ];
  const [r, g, b] = sectors[Math.min(5, Math.floor(hue / 60))];
  const lift = lightness - chroma / 2;
  return { r: (r + lift) * 255, g: (g + lift) * 255, b: (b + lift) * 255 };
}

/**
 * The HSL to show for sRGB channels: `rgbToHsl`, except where the conversion arithmetic would
 * read back into a neighbouring 8-bit channel (at a half-byte boundary such as 127.5), it is
 * moved a negligible distance inside each channel's own byte first, so `hsl()` text written from
 * it parses back to the same bytes.
 */
export function displayHsl(rgb: Rgb): Hsl {
  const hsl = rgbToHsl(rgb);
  const back = hslToRgb(hsl);
  const same = (x: number, y: number) => Math.round(x) === Math.round(y);
  if (same(back.r, rgb.r) && same(back.g, rgb.g) && same(back.b, rgb.b)) return hsl;
  const inside = (value: number) =>
    Math.max(0, Math.min(255, value + Math.sign(Math.round(value) - value) * 1e-10));
  return rgbToHsl({ r: inside(rgb.r), g: inside(rgb.g), b: inside(rgb.b) });
}

/** OKLab: perceived lightness 0–1 and the green–red (`a`) and blue–yellow (`b`) axes. */
export interface Oklab {
  l: number;
  a: number;
  b: number;
}

/** OKLCh: OKLab in polar form; `h` (degrees) is `NaN` for a colour with no hue (a grey). */
export interface Oklch {
  l: number;
  c: number;
  h: number;
}

/** OKLab of sRGB channels. */
export function rgbToOklab({ r, g, b }: Rgb): Oklab {
  const [red, green, blue] = [r, g, b].map((value) => srgbToLinear(value / 255));
  const l = Math.cbrt(0.4122214708 * red + 0.5363325363 * green + 0.0514459929 * blue);
  const m = Math.cbrt(0.2119034982 * red + 0.6806995451 * green + 0.1073969566 * blue);
  const s = Math.cbrt(0.0883024619 * red + 0.2817188376 * green + 0.6299787005 * blue);
  return {
    l: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    a: 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    b: 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  };
}

/** sRGB channels of an OKLab colour, each clipped to the gamut (a browser gamut-maps instead). */
export function oklabToRgb({ l: lightness, a, b }: Oklab): Rgb {
  const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return linearToRgb({
    r: 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    g: -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    b: -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  });
}

/** Below this chroma a hue is powerless (CSS Color 4 §9.4). */
const ACHROMATIC = 1e-4;

/** OKLCh of an OKLab colour; a grey's hue is `NaN`. */
export function oklabToOklch({ l, a, b }: Oklab): Oklch {
  const c = Math.hypot(a, b);
  const h = c < ACHROMATIC ? Number.NaN : (Math.atan2(b, a) * 180) / Math.PI;
  return { l, c, h: h < 0 ? h + 360 : h };
}

/** OKLab of an OKLCh colour; a `NaN` hue counts as 0. */
export function oklchToOklab({ l, c, h }: Oklch): Oklab {
  const radians = ((Number.isNaN(h) ? 0 : h) * Math.PI) / 180;
  return { l, a: c * Math.cos(radians), b: c * Math.sin(radians) };
}
