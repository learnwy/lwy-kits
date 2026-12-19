// Two folders below src/: `@/` reaches anywhere in the bundle's sources, statically or lazily.
import { main } from '@/main-entry';

export const part = main;
export const loadEntity = () => import('@/entity');
