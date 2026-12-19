// H graph-derived declaration/resource stage; no function body or Source issuer is supplied.
import type { lwyConstructor0, LType_S0 } from 'synthetic/types';
import { UNIT, type Unit, type Call } from '@learnwy/app-core/values';
import type { CallContextV1 } from '@learnwy/app-core/runtime';
type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
type Assert<T extends true> = T;
const contract: [
  Assert<Same<Parameters<typeof lwyConstructor0>, [CallContextV1]>>,
  Assert<Same<ReturnType<typeof lwyConstructor0>, Call<Unit>>>,
] = [true, true];
const token: LType_S0 = UNIT;
if (token !== UNIT || contract.some((value) => !value)) throw new Error('derived constructor');
