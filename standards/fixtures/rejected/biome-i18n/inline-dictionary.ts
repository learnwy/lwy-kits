// Rejected fixture: a hand-written dictionary passed to `useI18n` (the no-handwritten-i18n
// rejects: plugin no-handwritten-i18n
// plugin); the dictionary is generated from a `<name>.strings.json` catalog.
import { useI18n } from '@learnwy/ui';

export function useTitle(): string {
  const { t } = useI18n({ Settings: 'Settings' });
  return t('Settings');
}
