// Fixture for ts-resolve.test.mjs: every relative import is extensionless.
import { folder } from './folder';
import { helper } from './kind.helpers';
import { plain } from './plain';

export const names: readonly string[] = [plain, folder, helper];
