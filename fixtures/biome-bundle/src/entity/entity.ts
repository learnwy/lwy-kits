// One folder below src/: another folder's module through `@/`, and a module beside it.
import { main } from '@/main-entry';
import { part } from './part';

export const entity = [main, part];
