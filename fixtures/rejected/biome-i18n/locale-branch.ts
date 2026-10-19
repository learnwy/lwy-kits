// Rejected fixture: a code path for a Chinese locale (the no-handwritten-i18n plugin); each
// rejects: plugin no-handwritten-i18n
// language's text is a catalog entry.
export function separator(locale: string): string {
  return locale === 'zh-CN' ? '-' : ', ';
}
