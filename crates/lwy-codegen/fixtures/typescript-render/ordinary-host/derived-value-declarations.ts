// Real newtype/lifecycle declarations, with no generated body or Source authority.
import type {
  LType_S0, LType_S1, lwy_LType_S0_clone, lwy_LType_S0_release,
} from 'synthetic/types';
import { UNIT, type Call, type Unit } from '@learnwy/app-core/values';
import type { CallContextV1 } from '@learnwy/app-core/runtime';
type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
type Assert<T extends true> = T;
type ValueModule = typeof import('synthetic/types');
// @ts-expect-error Newtype construction remains in the defining module.
type PrivateMake = ValueModule['lwy_LType_S0_make'];
// @ts-expect-error Underlying projection remains in the defining module.
type PrivateUnderlying = ValueModule['lwy_LType_S0_get'];
const contracts: [
  Assert<Same<Parameters<typeof lwy_LType_S0_clone>, [CallContextV1, LType_S0]>>,
  Assert<Same<ReturnType<typeof lwy_LType_S0_clone>, Call<LType_S0>>>,
  Assert<Same<Parameters<typeof lwy_LType_S0_release>, [CallContextV1, LType_S0]>>,
  Assert<Same<ReturnType<typeof lwy_LType_S0_release>, Call<Unit>>>,
] = [true, true, true, true];
const unit: LType_S1 = UNIT;
if (unit !== UNIT || contracts.some((contract) => !contract)) throw new Error('derived value contract');
