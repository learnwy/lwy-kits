// The CSS absolute length units in CSS px (CSS Values and Units Level 4, section 6.2,
// https://www.w3.org/TR/css-values-4/#absolute-lengths): 1in = 96px = 2.54cm, 1pt = 1/72in,
// 1pc = 1/6in, 1Q = 1/40cm.

/** A CSS absolute length unit, written as CSS writes it (`Q` upper case). */
export type CssAbsoluteUnit = 'px' | 'cm' | 'mm' | 'Q' | 'in' | 'pt' | 'pc';

/** CSS px in one inch: the anchor of every absolute unit. */
export const CSS_PX_PER_INCH = 96;

/** CSS px in one of each absolute unit. */
export const CSS_PX_PER_UNIT: Readonly<Record<CssAbsoluteUnit, number>> = {
  px: 1,
  cm: CSS_PX_PER_INCH / 2.54,
  mm: CSS_PX_PER_INCH / 25.4,
  Q: CSS_PX_PER_INCH / 101.6,
  in: CSS_PX_PER_INCH,
  pt: CSS_PX_PER_INCH / 72,
  pc: CSS_PX_PER_INCH / 6,
};
