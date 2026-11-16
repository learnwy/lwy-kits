// rejects: plugin no-test-import
import { harness } from '@/features/lore/tests/harness';

export function useHarness() {
  return harness;
}
