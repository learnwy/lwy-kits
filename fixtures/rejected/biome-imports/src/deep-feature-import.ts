// Rejected fixture: reaching three segments deep into another feature's internal files.
// rejects: plugin no-deep-feature-import
import { helper } from '@/features/focus/sync/internal-helper';

export const value = helper;
