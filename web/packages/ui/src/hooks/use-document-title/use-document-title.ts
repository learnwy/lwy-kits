import { useEffect } from 'react';
import { useLocale } from '#ui/hooks/use-i18n';

/**
 * A standalone page's document wording: the tab title `<title> · lwy` and the root element's
 * `lang`, the reader's locale, so assistive technology reads the page in its language. Call it
 * once, from the page component, with the translated title.
 */
export function useDocumentTitle(title: string): void {
  const locale = useLocale();
  useEffect(() => {
    document.documentElement.lang = locale;
    document.title = `${title} · lwy`;
  }, [locale, title]);
}
