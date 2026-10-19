// Toasts — transient notifications in one polite live region at the bottom corner. An error
// toast is an `alert`. A self-dismissing toast pauses while the pointer or focus is on it, so it
// never disappears while it is being read or acted on.
import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { Icon, Icons } from '#ui/components/icon';
import { noticeTimeout, noticeToneClass } from '#ui/components/notice';
import { toastMessages } from './toast.strings';
import type { ToastApi, ToastId, ToastOptions, ToastProviderProps } from './types';

interface ShownToast extends Required<Pick<ToastOptions, 'tone' | 'title'>> {
  id: ToastId;
  description?: ToastOptions['description'];
  duration: number | null;
}

const ToastContext = createContext<ToastApi | null>(null);

/** The toast API of the nearest `ToastProvider`. */
export function useToast(): ToastApi {
  const api = useContext(ToastContext);
  if (!api) throw new Error('useToast needs a ToastProvider above it');
  return api;
}

function ToastItem({
  toast,
  onDismiss,
  dismissLabel,
}: {
  toast: ShownToast;
  onDismiss: (id: ToastId) => void;
  dismissLabel: string;
}) {
  const [paused, setPaused] = useState(false);
  useEffect(() => {
    if (paused || toast.duration === null) return;
    const timer = window.setTimeout(() => onDismiss(toast.id), toast.duration);
    return () => window.clearTimeout(timer);
  }, [paused, toast.duration, toast.id, onDismiss]);
  return (
    <li
      // The region announces the others politely; an error interrupts.
      role={toast.tone === 'crit' ? 'alert' : undefined}
      onMouseEnter={() => setPaused(true)}
      onMouseLeave={() => setPaused(false)}
      onFocus={() => setPaused(true)}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setPaused(false);
      }}
      className={`pointer-events-auto relative break-words rounded-[var(--radius-sm)] border py-3 pr-11 pl-4 text-fs-4 text-fg shadow-[var(--shadow-popover)] ${noticeToneClass[toast.tone]}`}
    >
      <button
        type="button"
        onClick={() => onDismiss(toast.id)}
        aria-label={dismissLabel}
        title={dismissLabel}
        className="absolute top-2 right-2 rounded-md p-1 text-fg-dim hover:bg-panel-2 hover:text-fg"
      >
        <Icon name={Icons.Close} size={14} />
      </button>
      <p className="m-0 font-semibold">{toast.title}</p>
      {toast.description != null && <div className="mt-1">{toast.description}</div>}
    </li>
  );
}

export function ToastProvider({ children }: ToastProviderProps) {
  const { t } = useI18n(toastMessages);
  const [toasts, setToasts] = useState<ShownToast[]>([]);
  const nextId = useRef(0);

  const dismiss = useCallback((id: ToastId) => {
    setToasts((shown) => shown.filter((toast) => toast.id !== id));
  }, []);

  const show = useCallback((options: ToastOptions): ToastId => {
    nextId.current += 1;
    const tone = options.tone ?? 'info';
    const toast: ShownToast = {
      id: nextId.current,
      tone,
      title: options.title,
      description: options.description,
      duration: options.duration === undefined ? noticeTimeout(tone) : options.duration,
    };
    setToasts((shown) => [...shown, toast]);
    return toast.id;
  }, []);

  const api = useMemo<ToastApi>(() => ({ show, dismiss }), [show, dismiss]);

  return (
    <ToastContext.Provider value={api}>
      {children}
      {/* The live region stays mounted, so screen readers announce the toasts added to it. */}
      <section
        aria-label={t('Notifications')}
        aria-live="polite"
        className="pointer-events-none fixed right-4 bottom-4 z-50 w-[min(360px,calc(100vw-2rem))]"
      >
        <ol className="m-0 flex list-none flex-col gap-2 p-0">
          {toasts.map((toast) => (
            <ToastItem
              key={toast.id}
              toast={toast}
              onDismiss={dismiss}
              dismissLabel={t('Dismiss notification')}
            />
          ))}
        </ol>
      </section>
    </ToastContext.Provider>
  );
}
