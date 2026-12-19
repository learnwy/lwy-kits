import { useEffect, useId, useRef } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { Icon, Icons } from '#ui/components/icon';
import { drawerMessages } from './drawer.strings';
import type { DrawerProps } from './types';

export function Drawer({
  open,
  onClose,
  confirmClose,
  title,
  path,
  files,
  side = 'end',
  id,
  className,
  closeLabel,
  children,
}: DrawerProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();
  const { t } = useI18n(drawerMessages);
  useEffect(() => {
    if (open) dialog.current?.showModal();
    else dialog.current?.close();
  }, [open]);
  /** Runs `leave` once `confirmClose` allows it (at once without one). */
  const guarded = async (leave: (() => void) | undefined) => {
    if (confirmClose && !(await confirmClose())) return;
    leave?.();
  };
  const requestClose = () => void guarded(onClose);
  return (
    <dialog
      ref={dialog}
      id={id}
      className={className ? `lwy-detail-dialog ${className}` : 'lwy-detail-dialog'}
      data-side={side}
      aria-labelledby={titleId}
      onCancel={(event) => {
        event.preventDefault();
        requestClose();
      }}
      onClose={onClose}
      onClick={(event) => {
        if (event.target === event.currentTarget) requestClose();
      }}
    >
      <div className="lwy-detail-panel">
        <header className="flex flex-shrink-0 items-center gap-2.5 border-b border-border px-[18px] py-3.5">
          <span id={titleId} className="break-words font-mono text-[14px] font-semibold">
            {title ?? t('drawer.title')}
          </span>
          {path != null && (
            <span className="break-all font-mono text-fs-2 text-fg-dim">{path}</span>
          )}
          <button
            type="button"
            autoFocus
            onClick={requestClose}
            aria-label={closeLabel ?? t('drawer.close')}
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
                onClick={file.active ? file.onSelect : () => void guarded(file.onSelect)}
                aria-pressed={file.active}
                className={`cursor-pointer rounded-full border px-2 py-0.5 font-mono text-[11.5px] ${file.active ? 'border-accent bg-accent-soft text-accent' : 'border-border bg-panel-2 text-fg-muted'}`}
              >
                {file.label}
              </button>
            ))}
          </div>
        )}
        <div className="relative m-[18px] mt-3 flex-1 overflow-auto">{children}</div>
      </div>
    </dialog>
  );
}
