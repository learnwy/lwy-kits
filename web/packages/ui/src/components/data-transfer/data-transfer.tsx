// DataTransferDialog — a page's data as a JSON file, out and back in: export by copying or
// downloading it, import by pasting it or choosing a file, which is read, checked, and confirmed
// before it replaces anything. The page supplies the file, the check, and the sentences that name
// its own things; the dialog owns the steps and the shared wording.
import { type ChangeEvent, useId, useState } from 'react';
import { Button } from '#ui/components/button';
import { CopyButton } from '#ui/components/copy-button';
import { Dialog, useConfirm } from '#ui/components/dialog';
import { Field } from '#ui/components/field';
import { Notice } from '#ui/components/notice';
import { TextArea } from '#ui/components/text-area';
import { downloadText } from '#ui/effects';
import { useI18n } from '#ui/hooks/use-i18n';
import { dataTransferMessages } from './data-transfer.strings';
import type { DataTransferDialogProps } from './types';

/**
 * Export (copy or download the JSON) and import (paste or pick a file, read, confirm). A file
 * that `read` refuses shows its sentence under the field, and nothing is replaced.
 */
export function DataTransferDialog<T>({
  open,
  onClose,
  exportText,
  fileName,
  read,
  countOf,
  onImport,
  words,
}: DataTransferDialogProps<T>) {
  const { t } = useI18n(dataTransferMessages);
  const { confirm, dialog } = useConfirm();
  const fileId = useId();
  const [text, setText] = useState('');
  const [error, setError] = useState<string>();
  const [status, setStatus] = useState<string>();
  const [downloadFailed, setDownloadFailed] = useState(false);

  const edit = (value: string) => {
    setText(value);
    setError(undefined);
    setStatus(undefined);
  };
  const pick = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file) return;
    let content: string;
    try {
      content = await file.text();
    } catch {
      // Moved, deleted, or no longer permitted since it was chosen.
      setStatus(undefined);
      setError(t('dataTransfer.import.unreadable'));
      return;
    }
    edit(content);
  };
  const replace = async () => {
    const result = read(text);
    if (!result.ok) {
      setError(result.error);
      return;
    }
    const incoming = countOf(result.value);
    const sure = await confirm({
      title: words.replaceTitle,
      message: words.replaceMessage(incoming),
      confirmLabel: t('dataTransfer.confirm.ok'),
      tone: 'danger',
    });
    if (!sure) return;
    onImport(result.value);
    setText('');
    setStatus(words.imported(incoming));
  };

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title={t('dataTransfer.title')}
      description={words.description}
      actions={<Button onClick={onClose}>{t('dataTransfer.close')}</Button>}
    >
      <section className="flex flex-col gap-2" data-part="export">
        <h3 className="m-0 text-fs-4 font-semibold">{t('dataTransfer.export')}</h3>
        <p className="m-0 text-fs-3 text-fg-muted">{words.exportSummary}</p>
        <div className="flex flex-wrap gap-2">
          <CopyButton text={exportText} label={t('dataTransfer.copy')} />
          <Button
            size="sm"
            icon="install"
            onClick={async () =>
              setDownloadFailed(
                (await downloadText(exportText, fileName, 'application/json')) === 'failed',
              )
            }
          >
            {t('dataTransfer.download')}
          </Button>
        </div>
        {downloadFailed && <Notice tone="warn">{t('dataTransfer.download.failed')}</Notice>}
      </section>
      <section className="flex flex-col gap-2 border-t border-border pt-3" data-part="import">
        <h3 className="m-0 text-fs-4 font-semibold">{t('dataTransfer.import')}</h3>
        <Field label={t('dataTransfer.import.text')} error={error}>
          <TextArea mono rows={6} spellCheck={false} value={text} onChange={edit} />
        </Field>
        <label htmlFor={fileId} className="text-fs-3 text-fg-muted">
          {t('dataTransfer.import.file')}
        </label>
        <input
          id={fileId}
          type="file"
          accept=".json,application/json"
          onChange={pick}
          className="max-w-full text-fs-3"
        />
        <div>
          <Button variant="primary" disabled={text.trim() === ''} onClick={replace}>
            {t('dataTransfer.import.go')}
          </Button>
        </div>
        <p role="status" className="m-0 text-fs-3 text-ok" data-part="import-status">
          {status}
        </p>
      </section>
      {dialog}
    </Dialog>
  );
}
