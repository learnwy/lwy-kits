import type { ReactNode } from 'react';
import type { ControlWiring } from '#ui/components/field';

interface NumberFieldCommonProps extends ControlWiring {
  /** The number shown; always a number (an emptied field stays empty only while typing). */
  value: number;
  /** Called with each number typed or slid to; an empty or unparsable text calls nothing. */
  onChange: (value: number) => void;
  /** The accessible name outside a `Field`; inside one the field's label names the control. */
  label?: string;
  /** The unit after the number, such as `px` or `%`. */
  unit?: ReactNode;
  step?: number | 'any';
}

/** A number control with no slider; its bounds are optional. */
export interface PlainNumberFieldProps extends NumberFieldCommonProps {
  min?: number;
  max?: number;
  slider?: false;
}

/** A number control with a slider beside it over `min`…`max`, both required. */
export interface SliderNumberFieldProps extends NumberFieldCommonProps {
  min: number;
  max: number;
  slider: true;
}

/**
 * A number with an optional unit and slider. Inside a `Field` the label names the number and the
 * slider, and the hint and error describe the number; outside one, pass `label`.
 */
export type NumberFieldProps = PlainNumberFieldProps | SliderNumberFieldProps;
