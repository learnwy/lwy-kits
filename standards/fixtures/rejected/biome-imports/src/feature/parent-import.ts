// An import that climbs to a sibling folder.
// rejects: plugin no-parent-import
import { other } from '../other';

export const value = other;
