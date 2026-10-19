// An alias does not make re-exporting another folder's content acceptable.
// rejects: plugin no-parent-import
export type { Contract, Other as Renamed } from '@/contracts';
