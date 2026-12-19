// Allowed forms for no-test-import: only an exact `tests` path segment is rejected, so a
// package or folder whose name merely contains the letters is untouched, as are ordinary
// source imports and same-folder modules.
import { component } from './component';
import { contest } from '@/features/contests/data';
import { helper } from '@/tests-helpers/shared';
import { fixture } from '../test-data/fixture';

export const allowed = [component, contest, helper, fixture];
