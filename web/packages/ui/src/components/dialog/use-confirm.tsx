// useConfirm — `confirm` and `prompt` as promises over the kit's Dialog, replacing
// window.confirm/prompt. One question is open at a time: asking again answers the open one as
// cancelled, and so does unmounting the owner, so no promise is left pending.
import { useCallback, useEffect, useRef, useState } from 'react';
import { ConfirmDialog, PromptDialog } from './question-dialogs';
import type { ConfirmApi, ConfirmOptions, PromptOptions } from './types';

type Question =
  | { id: number; kind: 'confirm'; options: ConfirmOptions; resolve: (answer: boolean) => void }
  | {
      id: number;
      kind: 'prompt';
      options: PromptOptions;
      resolve: (answer: string | null) => void;
    };

function cancel(question: Question): void {
  if (question.kind === 'confirm') question.resolve(false);
  else question.resolve(null);
}

export function useConfirm(): ConfirmApi {
  const [open, setOpen] = useState<Question | null>(null);
  const pending = useRef<Question | null>(null);
  const nextId = useRef(0);

  const ask = useCallback((question: Question) => {
    if (pending.current) cancel(pending.current);
    pending.current = question;
    setOpen(question);
  }, []);

  /** Closes `question` if it is still the open one; a replaced question was already answered. */
  const close = useCallback((question: Question): boolean => {
    if (pending.current !== question) return false;
    pending.current = null;
    setOpen(null);
    return true;
  }, []);

  useEffect(
    () => () => {
      if (pending.current) cancel(pending.current);
      pending.current = null;
    },
    [],
  );

  const confirm = useCallback(
    (options: ConfirmOptions) =>
      new Promise<boolean>((resolve) => {
        nextId.current += 1;
        ask({ id: nextId.current, kind: 'confirm', options, resolve });
      }),
    [ask],
  );

  const prompt = useCallback(
    (options: PromptOptions) =>
      new Promise<string | null>((resolve) => {
        nextId.current += 1;
        ask({ id: nextId.current, kind: 'prompt', options, resolve });
      }),
    [ask],
  );

  let dialog = null;
  if (open?.kind === 'confirm') {
    const question = open;
    dialog = (
      <ConfirmDialog
        key={question.id}
        options={question.options}
        onAnswer={(answer) => {
          if (close(question)) question.resolve(answer);
        }}
      />
    );
  } else if (open?.kind === 'prompt') {
    const question = open;
    dialog = (
      <PromptDialog
        key={question.id}
        options={question.options}
        onAnswer={(answer) => {
          if (close(question)) question.resolve(answer);
        }}
      />
    );
  }

  return { confirm, prompt, dialog };
}
