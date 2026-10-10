export type AppearanceMode = 'system' | 'light' | 'dark';
export type Palette = 'cobalt' | 'tide' | 'slate' | 'plum';
export type WorkspaceLayout = 'workspace' | 'focus';
export type Language = 'system' | 'en' | 'zh-CN';
export interface Preferences {
  mode: AppearanceMode;
  palette: Palette;
  layout: WorkspaceLayout;
  language: Language;
}
/** Presentation a host passes to an embedded document; layout stays the document's own. */
export type PresentationHint = Partial<Pick<Preferences, 'mode' | 'palette' | 'language'>>;
export interface PreferenceStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}
