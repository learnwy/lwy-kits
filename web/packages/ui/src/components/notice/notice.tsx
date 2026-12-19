// Notice — an inline message about the last outcome (info, success, warning, error). An error is
// an `alert`; the other tones are a polite `status`. The owner decides how long it stays
// (`useNotice` dismisses success and information by itself); the close button removes it at once.
import { useI18n } from '#ui/hooks/use-i18n';
import { Icon, Icons } from '#ui/components/icon';
import { noticeRole, noticeToneClass } from './notice.helpers';
import { noticeMessages } from './notice.strings';
import type { NoticeProps } from './types';

export function Notice({ tone, title, children, onDismiss }: NoticeProps) {
  const { t } = useI18n(noticeMessages);
  return (
    <div
      role={noticeRole(tone)}
      className={`relative break-words rounded-[var(--radius-sm)] border py-3 pl-4 text-fs-4 text-fg ${onDismiss ? 'pr-11' : 'pr-4'} ${noticeToneClass[tone]}`}
    >
      {onDismiss && (
        <button
          type="button"
          onClick={onDismiss}
          aria-label={t('notice.dismiss')}
          title={t('notice.dismiss')}
          className="absolute top-2 right-2 rounded-md p-1 text-fg-dim hover:bg-panel-2 hover:text-fg"
        >
          <Icon name={Icons.Close} size={14} />
        </button>
      )}
      {title != null && <p className="m-0 font-semibold">{title}</p>}
      {children != null && <div className={title != null ? 'mt-1' : undefined}>{children}</div>}
    </div>
  );
}
