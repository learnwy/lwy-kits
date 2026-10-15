// Rejected fixture: a relative import names the TypeScript extension (the
// no-ts-import-extension plugin); import `../../biome/preferences` instead.
import { parseMode } from '../../biome/preferences.ts';

export const mode = parseMode('dark');
