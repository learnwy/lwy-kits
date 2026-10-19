// Rejected fixture: an import names a folder's index file (style/noRestrictedImports); import
// rejects: lint/style/noRestrictedImports
// the folder instead, so the importer does not depend on how the folder lays out its facade.
import { preferences } from '../../biome/index.ts';

export const loaded = preferences;
