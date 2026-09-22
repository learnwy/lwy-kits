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
export interface PreferenceStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}
