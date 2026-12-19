export * from './use-i18n';
// The runtime is owned by `@learnwy/presentation`; `@learnwy/ui` keeps exporting it unchanged.
export {
  type CatalogLanguage,
  catalogLanguage,
  formatList,
  formatNumber,
  type ListFormatOptions,
  type ListType,
  type TranslationDictionary,
  type TranslationParameters,
  translate,
} from '@learnwy/presentation';
