// Rejected fixture: a lower layer importing upward from `@/pages/*`.
// rejects: plugin no-upward-page-import
import { PAGES } from '@/pages/registry';

export const count = Object.keys(PAGES).length;
