import { useCallback, useState } from 'react';
import type { ExampleChoice, ExamplesOptions } from './types';

/**
 * The example picker's plumbing for a tool page: which example the inputs hold, loading one,
 * and forgetting it once the reader edits. Pass `examples` to `ToolFrame` or `PageFrame`; call
 * `edited()` after a change of the reader's own, or wrap a setter in `editing(set)` so every
 * change through it does. The example data stays the page's (`*.examples.ts`).
 *
 * ```tsx
 * const { examples, editing } = useExamples(PACE_EXAMPLES, {
 *   apply: (example) => setInputs(example.inputs),
 *   label: (example) => t(example.label),
 *   pickerLabel: t('Examples'),
 * });
 * <ToolFrame examples={examples}>…<NumberField onChange={editing(setDistance)} />…</ToolFrame>
 * ```
 */
export function useExamples<E extends { id: string }>(
  examples: readonly E[],
  { apply, label, pickerLabel, initial }: ExamplesOptions<E>,
): ExampleChoice<E['id']> {
  const [loaded, setLoaded] = useState<E['id'] | undefined>(initial);
  const edited = useCallback(() => setLoaded(undefined), []);
  const editing = useCallback(
    <V>(set: (value: V) => void) =>
      (value: V) => {
        set(value);
        setLoaded(undefined);
      },
    [],
  );
  const load = (id: E['id']) => {
    const example = examples.find((item) => item.id === id);
    if (!example) return;
    apply(example);
    setLoaded(example.id);
  };
  return {
    examples: {
      items: examples.map((example) => ({ id: example.id, label: label(example) })),
      value: loaded,
      onChange: load,
      label: pickerLabel,
    },
    edited,
    editing,
  };
}
