// A `..` segment after a name still climbs.
// rejects: plugin no-parent-import
import { other } from './nested/../other';

export const value = other;
