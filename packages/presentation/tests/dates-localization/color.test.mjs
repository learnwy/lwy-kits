import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  displayHsl,
  hexToRgb,
  hslToRgb,
  linearToSrgb,
  mixColors,
  oklabToOklch,
  oklabToRgb,
  parseCssColor,
  relativeLuminance,
  rgbaToHex,
  rgbToHex,
  rgbToHsl,
  rgbToOklab,
  srgbToLinear,
} from '@learnwy/presentation';

/** The colour text parses; its channels. */
const color = (text) => {
  const parsed = parseCssColor(text);
  assert.equal(parsed.ok, true, `${text}: ${JSON.stringify(parsed)}`);
  return parsed.color;
};
const hex = (text) => rgbaToHex(color(text), { case: 'upper' });
const near = (actual, expected, tolerance = 1e-6) =>
  assert.ok(Math.abs(actual - expected) < tolerance, `${actual} ≉ ${expected}`);

test('hex colour text: 3, 4, 6, and 8 digits, every alpha byte preserved', () => {
  assert.equal(hex('#abc'), '#AABBCC');
  assert.equal(hex('#abcd'), '#AABBCCDD');
  assert.deepEqual(color('#ff000000'), { r: 255, g: 0, b: 0, alpha: 0 });
  for (let alpha = 0; alpha <= 255; alpha += 1) {
    const source = `#1a80ee${alpha.toString(16).padStart(2, '0')}`;
    assert.equal(rgbaToHex(color(source)), alpha === 255 ? '#1a80ee' : source);
  }
});

test('CSS percentages, space/slash syntax, hue units, and a wrapped hue', () => {
  assert.equal(hex('rgb(100% 0% 0% / 50%)'), '#FF000080');
  assert.equal(hex('rgb(\n100%\n0%\n0% / 50%)'), '#FF000080');
  assert.equal(hex('hsl(.5turn 100% 50% / .25)'), '#00FFFF40');
  assert.equal(hex(`hsl(${Math.PI}rad, 100%, 50%)`), '#00FFFF');
  assert.equal(hex('hsl(200grad 100% 50%)'), '#00FFFF');
  assert.equal(hex('hsl(-120deg 100% 50%)'), '#0000FF');
  assert.equal(hex('hsl(720 0% 40%)'), '#666666');
  assert.equal(color('rgb(12.5 24.25 36.125 / .12345678)').alpha, 0.12345678);
  assert.equal(color('rgba(255, 0, 0, .5)').alpha, 0.5);
});

test('malformed colour text is refused with a code, never clamped', () => {
  const refusals = {
    red: 'unknown-form',
    '#12': 'hex-digits',
    '#ggg': 'hex-digits',
    'rgb(256 0 0)': 'out-of-range',
    'rgb(1 2)': 'channel-count',
    'rgb(1, 2, 3 / 1)': 'mixed-syntax',
    'rgb(1 2 3 / 2)': 'out-of-range',
    'hsl(0 50 50)': 'hsl-needs-percent',
    'hsl(0 101% 50%)': 'out-of-range',
    'rgb(NaN 0 0)': 'not-a-number',
    'rgb(0 0 0 /)': 'not-a-number',
    'rgb(1 2 3 4)': 'channel-count',
    'rgb(1,2,3,)': 'channel-count',
    'hsl(1e400deg 50% 50%)': 'not-a-number',
    'hsl(1e308turn 50% 50%)': 'hue-out-of-range',
  };
  for (const [text, error] of Object.entries(refusals)) {
    assert.deepEqual(parseCssColor(text), { ok: false, error }, text);
  }
});

test('HSL and RGB convert both ways', () => {
  assert.deepEqual(rgbToHsl({ r: 255, g: 0, b: 0 }), { h: 0, s: 100, l: 50 });
  assert.deepEqual(rgbToHsl({ r: 128, g: 128, b: 128 }), { h: 0, s: 0, l: (128 / 255) * 100 });
  assert.deepEqual(hslToRgb({ h: 120, s: 100, l: 25 }), { r: 0, g: 127.5, b: 0 });
  for (const sample of ['#2563eb', '#f5f5f4', '#7c3aed', '#000000']) {
    assert.equal(rgbToHex(hslToRgb(rgbToHsl(hexToRgb(sample)))), sample);
  }
});

test('displayHsl reads back into the same bytes at half-byte boundaries', () => {
  for (const r of [0.5, 63.5, 127.5, 254.5]) {
    for (const g of [1.5, 191.5]) {
      for (const b of [0.49999999999999994, 127.49999999999999]) {
        const rgb = { r, g, b };
        const back = hslToRgb(displayHsl(rgb));
        assert.deepEqual(
          [back.r, back.g, back.b].map(Math.round),
          [r, g, b].map(Math.round),
          JSON.stringify(rgb),
        );
      }
    }
  }
  // Written as hsl() text and parsed again, a grey at a half byte keeps its byte too.
  for (const level of [0.5, 63.5, 127.5, 191.5, 254.5]) {
    const { h, s, l } = displayHsl({ r: level, g: level, b: level });
    assert.equal(color(`hsl(${h}, ${s}%, ${l}%)`).r.toFixed(0), Math.round(level).toFixed(0));
  }
});

test('the sRGB transfer function round-trips and matches WCAG luminance', () => {
  for (const value of [0, 0.002, 0.04045, 0.5, 1]) near(linearToSrgb(srgbToLinear(value)), value);
  near(relativeLuminance('#808080'), srgbToLinear(128 / 255));
});

test('OKLab: white is lightness 1, a grey has no hue, and sRGB round-trips', () => {
  const white = rgbToOklab({ r: 255, g: 255, b: 255 });
  near(white.l, 1, 1e-4);
  assert.ok(Number.isNaN(oklabToOklch(rgbToOklab({ r: 128, g: 128, b: 128 })).h));
  const red = oklabToOklch(rgbToOklab({ r: 255, g: 0, b: 0 }));
  near(red.h, 29.23, 0.05);
  for (const sample of ['#2563eb', '#ff8800', '#000000', '#ffffff']) {
    assert.equal(rgbToHex(oklabToRgb(rgbToOklab(hexToRgb(sample)))), sample);
  }
});

test('mixing is premultiplied: transparent black to white is white at half opacity', () => {
  const clear = { color: '#000000', alpha: 0 };
  const white = { color: '#ffffff', alpha: 1 };
  for (const space of ['srgb', 'srgb-linear', 'oklab', 'oklch']) {
    assert.deepEqual(
      mixColors(clear, white, 0.5, { space }),
      { color: '#ffffff', alpha: 0.5 },
      space,
    );
  }
  // Both ends transparent: the plain blend stands in.
  const mid = mixColors(clear, { color: '#ffffff', alpha: 0 }, 0.5, { space: 'srgb' });
  assert.deepEqual(mid, { color: '#808080', alpha: 0 });
});

test('mixing happens in the chosen space, as color-mix() does', () => {
  const black = { color: '#000000', alpha: 1 };
  const white = { color: '#ffffff', alpha: 1 };
  // color-mix(in oklab, black, white) is rgb(99 99 99); in linear light, rgb(188 188 188).
  assert.equal(mixColors(black, white, 0.5, { space: 'oklab' }).color, '#636363');
  assert.equal(mixColors(black, white, 0.5, { space: 'srgb-linear' }).color, '#bcbcbc');
  assert.equal(mixColors(black, white, 0.5, { space: 'srgb' }).color, '#808080');
  assert.equal(mixColors(black, white, 0, { space: 'oklch' }).color, '#000000');
  assert.equal(mixColors(black, white, 1, { space: 'oklch' }).color, '#ffffff');
});

test('OKLCh goes the shorter or the longer way round, and a grey keeps the other hue', () => {
  const red = { color: '#ff0000', alpha: 1 };
  const blue = { color: '#0000ff', alpha: 1 };
  const channels = (hue) => hexToRgb(mixColors(red, blue, 0.5, { space: 'oklch', hue }).color);
  // Red (29°) to blue (264°): the shorter way passes magenta, the longer way passes green.
  const shorter = channels('shorter');
  const longer = channels('longer');
  assert.ok(shorter.r > shorter.g, JSON.stringify(shorter));
  assert.ok(longer.g > longer.r, JSON.stringify(longer));
  const grey = { color: '#808080', alpha: 1 };
  assert.equal(
    mixColors(grey, red, 0.5, { space: 'oklch' }).color,
    mixColors(grey, red, 0.5, { space: 'oklab' }).color,
  );
});
