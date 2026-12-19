// Compile against actual declaration-stage files through normal package exports.
import type { LType_S0 } from 'synthetic/types/flags';
import type { LAlias_S0 } from 'synthetic/types/aliases';
export function useAlias(value: LAlias_S0): LType_S0 {
  return value;
}
export function useOriginal(value: LType_S0): LAlias_S0 {
  return value;
}
