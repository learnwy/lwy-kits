// Dialog — a modal DOM <dialog> (works in browsers and in the apps' WKWebView alike). showModal
// makes the rest of the page inert, so focus stays inside; Escape cancels; on close, focus
// returns to the element that had it when the dialog opened.
import { useEffect, useId, useRef } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { dialogMessages } from './dialog.strings';
import type { DialogProps } from './types';

const FOCUSABLE =
  'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), ' +
  'textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

export function Dialog({
  open,
  onClose,
  title,
  description,
  children,
  actions,
  initialFocus,
  dismissible = true,
  size,
  showCloseButton = false,
}: DialogProps) {
  const { t } = useI18n(dialogMessages);
  const dialog = useRef<HTMLDialogElement>(null);
  const bodyRef = useRef<HTMLDivElement>(null);
  const titleId = useId();
  const descriptionId = useId();

  useEffect(() => {
    const node = dialog.current;
    if (!open || !node) return;
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    if (!node.open) node.showModal();
    (
      initialFocus?.current ??
      bodyRef.current?.querySelector<HTMLElement>(FOCUSABLE) ??
      node.querySelector<HTMLElement>(FOCUSABLE)
    )?.focus();
    return () => {
      if (node.open) node.close();
      if (previous?.isConnected) previous.focus();
    };
  }, [open, initialFocus]);

  return (
    // biome-ignore lint/a11y/useKeyWithClickEvents: the click closes from the backdrop; Escape is the keyboard path (the native cancel event)
    <dialog
      ref={dialog}
      className="lwy-dialog"
      data-size={size && size !== 'md' ? size : undefined}
      aria-labelledby={titleId}
      aria-describedby={description != null ? descriptionId : undefined}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClick={(event) => {
        if (dismissible && event.target === event.currentTarget) onClose();
      }}
    >
      <div className="flex flex-col gap-3 p-5">
        <div className="flex items-start justify-between gap-3">
          <div className="min-w-0 flex-1">
            <h2 id={titleId} className="m-0 text-fs-heading font-semibold text-fg">
              {title}
            </h2>
            {description != null && (
              <p id={descriptionId} className="m-0 mt-1 text-fs-4 text-fg-muted">
                {description}
              </p>
            )}
          </div>
          {dismissible && showCloseButton && (
            <button
              type="button"
              aria-label={t('dialog.close')}
              title={t('dialog.close')}
              onClick={onClose}
              className="-mr-1 -mt-1 inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-[var(--radius-sm)] border-0 bg-transparent text-fg-muted transition-colors hover:bg-panel-2 hover:text-fg"
            >
              <svg width="15" height="15" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                <path
                  d="M4 4l8 8M12 4l-8 8"
                  stroke="currentColor"
                  strokeWidth="1.6"
                  strokeLinecap="round"
                />
              </svg>
            </button>
          )}
        </div>
        <div ref={bodyRef} className="flex min-w-0 flex-col gap-3">
          {children}
          {actions != null && <div className="mt-2 flex justify-end gap-2">{actions}</div>}
        </div>
      </div>
    </dialog>
  );
}
