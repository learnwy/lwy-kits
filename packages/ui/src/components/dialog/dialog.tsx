// Dialog — a modal DOM <dialog> (works in browsers and in the apps' WKWebView alike). showModal
// makes the rest of the page inert, so focus stays inside; Escape cancels; on close, focus
// returns to the element that had it when the dialog opened.
import { useEffect, useId, useRef } from 'react';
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
}: DialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();
  const descriptionId = useId();

  useEffect(() => {
    const node = dialog.current;
    if (!open || !node) return;
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    if (!node.open) node.showModal();
    (initialFocus?.current ?? node.querySelector<HTMLElement>(FOCUSABLE))?.focus();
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
        <h2 id={titleId} className="m-0 text-fs-heading font-semibold text-fg">
          {title}
        </h2>
        {description != null && (
          <p id={descriptionId} className="m-0 text-fs-4 text-fg-muted">
            {description}
          </p>
        )}
        {children}
        {actions != null && <div className="mt-2 flex justify-end gap-2">{actions}</div>}
      </div>
    </dialog>
  );
}
