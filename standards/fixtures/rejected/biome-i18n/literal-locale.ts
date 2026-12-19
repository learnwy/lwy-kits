// Rejected fixture: `translate` with a literal locale (the no-handwritten-i18n plugin); the
// rejects: plugin no-handwritten-i18n
// locale comes from `useI18n` or the host.
import { translate } from '@learnwy/presentation';
import { labelMessages } from './labels.strings';

export const title = translate('zh-CN', labelMessages, 'Settings');
