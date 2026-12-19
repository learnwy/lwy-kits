export type {
  AppearanceMode,
  Language,
  Palette,
  Preferences,
  PresentationHint,
  WorkspaceLayout,
} from '@learnwy/presentation';
export interface PreferenceStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}
