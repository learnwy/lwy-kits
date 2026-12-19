// Real constant-index tuple declarations; no generated function body is invoked.
import type {
  LType_S2, LType_S3, lwy_LType_S3_get_item0, lwy_LType_S3_get_item1,
} from 'synthetic/types';
import type { CallContextV1 } from '@learnwy/app-core/runtime';
import type { Call } from '@learnwy/app-core/values';
type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
type Assert<T extends true> = T;
const contracts: [
  Assert<Same<Parameters<typeof lwy_LType_S3_get_item0>, [CallContextV1, LType_S3]>>,
  Assert<Same<Parameters<typeof lwy_LType_S3_get_item1>, [CallContextV1, LType_S3]>>,
  Assert<Same<ReturnType<typeof lwy_LType_S3_get_item0>, Call<LType_S2>>>,
  Assert<Same<ReturnType<typeof lwy_LType_S3_get_item1>, Call<LType_S2>>>,
] = [true, true, true, true];
if (contracts.some((contract) => !contract)) throw new Error('derived tuple contract');
