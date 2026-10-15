export * from './use-i18n';
// The runtime is owned by `@lwy/presentation`; `@lwy/ui` keeps exporting it unchanged.
export {
  type CatalogLanguage,
  catalogLanguage,
  formatNumber,
  type TranslationDictionary,
  type TranslationParameters,
  translate,
} from '@lwy/presentation';
