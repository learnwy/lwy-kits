import { useEffect, useId, useRef } from 'react';
import { useI18n } from '../../hooks/use-i18n';
import { Icon, Icons } from '../icon';
import { drawerMessages } from './drawer.strings';
import type { DrawerProps } from './types';

export function Drawer({ open, onClose, title, path, files, children }: DrawerProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();
  const { t } = useI18n(drawerMessages);
  useEffect(() => {
    if (open) dialog.current?.showModal();
    else dialog.current?.close();
  }, [open]);
  return (
    <dialog
      ref={dialog}
      className="lwy-detail-dialog"
      aria-labelledby={titleId}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClose={onClose}
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="lwy-detail-panel">
        <header className="flex flex-shrink-0 items-center gap-2.5 border-b border-border px-[18px] py-3.5">
          <span id={titleId} className="break-words font-mono text-[14px] font-semibold">
            {title ?? t('Details')}
          </span>
          {path != null && (
            <span className="break-all font-mono text-fs-2 text-fg-dim">{path}</span>
          )}
          <button
            type="button"
            autoFocus
            onClick={onClose}
            aria-label={t('Close (Esc)')}
            className="ml-auto shrink-0 rounded-md p-1.5 text-fg-muted hover:bg-panel-2 hover:text-fg"
          >
            <Icon name={Icons.Close} size={18} />
          </button>
        </header>
        {files && files.length > 1 && (
          <div className="flex flex-wrap gap-1.5 px-[18px] pt-2.5">
            {files.map((file) => (
              <button
                type="button"
                key={file.label}
                onClick={file.onSelect}
                aria-pressed={file.active}
                className={`cursor-pointer rounded-full border px-2 py-0.5 font-mono text-[11.5px] ${file.active ? 'border-accent bg-accent-soft text-accent' : 'border-border bg-panel-2 text-fg-muted'}`}
              >
                {file.label}
              </button>
            ))}
          </div>
        )}
        <div className="m-[18px] mt-3 flex-1 overflow-auto">{children}</div>
      </div>
    </dialog>
  );
}
