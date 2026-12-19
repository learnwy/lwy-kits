// The two question dialogs behind `useConfirm`: a yes/no confirmation and a one-field prompt.
import { type FormEvent, useId, useRef, useState } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { Button } from '#ui/components/button';
import { Field } from '#ui/components/field';
import { TextInput } from '#ui/components/text-input';
import { Dialog } from './dialog';
import { dialogMessages } from './dialog.strings';
import type { ConfirmOptions, PromptOptions } from './types';

export function ConfirmDialog({
  options,
  onAnswer,
}: {
  options: ConfirmOptions;
  onAnswer: (confirmed: boolean) => void;
}) {
  const { t } = useI18n(dialogMessages);
  const cancel = useRef<HTMLButtonElement>(null);
  const accept = useRef<HTMLButtonElement>(null);
  const danger = options.tone === 'danger';
  return (
    <Dialog
      open
      onClose={() => onAnswer(false)}
      title={options.title}
      description={options.message}
      // A destructive question starts on the safe answer.
      initialFocus={danger ? cancel : accept}
      actions={
        <>
          <Button ref={cancel} onClick={() => onAnswer(false)}>
            {options.cancelLabel ?? t('dialog.cancel')}
          </Button>
          <Button
            ref={accept}
            variant={danger ? 'danger' : 'primary'}
            onClick={() => onAnswer(true)}
          >
            {options.confirmLabel ?? t('dialog.ok')}
          </Button>
        </>
      }
    />
  );
}

export function PromptDialog({
  options,
  onAnswer,
}: {
  options: PromptOptions;
  onAnswer: (value: string | null) => void;
}) {
  const { t } = useI18n(dialogMessages);
  const formId = useId();
  const input = useRef<HTMLInputElement>(null);
  const [value, setValue] = useState(options.initialValue ?? '');
  // Validation starts at the first submit, then follows every change.
  const [checked, setChecked] = useState(false);
  const error = checked ? (options.validate?.(value) ?? null) : null;
  const submit = (event: FormEvent) => {
    event.preventDefault();
    setChecked(true);
    if (options.validate?.(value) != null) return;
    onAnswer(value);
  };
  return (
    <Dialog
      open
      onClose={() => onAnswer(null)}
      title={options.title}
      description={options.message}
      initialFocus={input}
      actions={
        <>
          <Button onClick={() => onAnswer(null)}>
            {options.cancelLabel ?? t('dialog.cancel')}
          </Button>
          <Button type="submit" form={formId} variant="primary">
            {options.confirmLabel ?? t('dialog.ok')}
          </Button>
        </>
      }
    >
      <form id={formId} onSubmit={submit} noValidate>
        <Field label={options.label} error={error}>
          <TextInput
            ref={input}
            value={value}
            onChange={setValue}
            placeholder={options.placeholder}
            autoComplete="off"
          />
        </Field>
      </form>
    </Dialog>
  );
}
