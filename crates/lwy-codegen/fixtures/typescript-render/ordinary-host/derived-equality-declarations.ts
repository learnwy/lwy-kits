// Actual requested Eq declaration, consumed through normal package exports.
import type { LType_S0, LType_S2, lwy_LType_S0_equal } from 'synthetic/types';
import type { CallContextV1 } from '@learnwy/app-core/runtime';
import type { Call } from '@learnwy/app-core/values';
type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
type Assert<T extends true> = T;
const contracts: [
  Assert<Same<Parameters<typeof lwy_LType_S0_equal>, [CallContextV1, LType_S0, LType_S0]>>,
  Assert<Same<ReturnType<typeof lwy_LType_S0_equal>, Call<LType_S2>>>,
] = [true, true];
if (contracts.some((contract) => !contract)) throw new Error('derived equality contract');
