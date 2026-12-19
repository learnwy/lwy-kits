// Actual product declarations and normal APP exports; this stage supplies no bodies.
import type {
  lwyOperation3, lwyOperation4, LType_S0, LType_S2,
} from 'synthetic/types';
import type { CallContextV1 } from '@learnwy/app-core/runtime';
import type { Call } from '@learnwy/app-core/values';

type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
type Assert<T extends true> = T;
type ProductModule = typeof import('synthetic/types');
// @ts-expect-error Construction with a private field stays inside its owner module.
type PrivateConstructor = ProductModule['lwyOperation0'];
// @ts-expect-error A private field projection is unavailable to package consumers.
type PrivateProjection = ProductModule['lwyOperation5'];
// @ts-expect-error A private field update is unavailable to package consumers.
type PrivateUpdate = ProductModule['lwyOperation6'];
const contracts: [
  Assert<Same<Parameters<typeof lwyOperation3>, [CallContextV1, LType_S0]>>,
  Assert<Same<ReturnType<typeof lwyOperation3>, Call<LType_S2>>>,
  Assert<Same<Parameters<typeof lwyOperation4>, [CallContextV1, LType_S0, LType_S2]>>,
  Assert<Same<ReturnType<typeof lwyOperation4>, Call<LType_S0>>>,
] = [true, true, true, true];
if (contracts.some((contract) => !contract)) throw new Error('derived product contract');
