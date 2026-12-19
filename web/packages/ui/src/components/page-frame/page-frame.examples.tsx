import { useI18n } from '#ui/hooks/use-i18n';
import { Select } from '#ui/components/form';
import { pageFrameMessages } from './page-frame.strings';
import type { ToolExamples } from './types';

/** The prompt option's value: no example loaded. Ids are the page's, never empty. */
const NONE = '';

/**
 * The example picker at the start of a page's actions (`PageFrame`'s and `ToolFrame`'s
 * `examples`): a select of the page's named examples, named by its label. While no example is
 * loaded it shows a prompt option; choosing an example hands its id to the page, which loads it.
 */
export function PageExamplePicker<Id extends string>({
  items,
  value,
  onChange,
  label,
}: ToolExamples<Id>) {
  const { t } = useI18n(pageFrameMessages);
  const name = label ?? t('pageFrame.examples.label');
  const options = items.map((item) => ({ value: item.id, label: item.label }));
  return (
    <span className="lwy-tool-examples" data-part="examples">
      <Select
        ariaLabel={name}
        value={value ?? NONE}
        options={
          value === undefined
            ? [{ value: NONE, label: t('pageFrame.examples.prompt') }, ...options]
            : options
        }
        onChange={(id) => {
          const chosen = items.find((item) => item.id === id);
          if (chosen) onChange(chosen.id);
        }}
      />
    </span>
  );
}
