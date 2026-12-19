// H declaration/resource-stage witness; no Source program or generated body is supplied.
import type { LType_S0, makeUnit } from 'synthetic/unit/types';
import { UNIT, type Unit, type Call } from '@learnwy/app-core/values';
import type { CallContextV1 } from '@learnwy/app-core/runtime';

type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
type Assert<T extends true> = T;
const contract: [
  Assert<Same<LType_S0, Unit>>,
  Assert<Same<Parameters<typeof makeUnit>, [CallContextV1]>>,
  Assert<Same<ReturnType<typeof makeUnit>, Call<Unit>>>,
] = [true, true, true];
const unit: LType_S0 = UNIT;

// @ts-expect-error Undefined is not the canonical Unit token.
const rejected: LType_S0 = undefined;
void rejected;
if (unit !== UNIT || contract.some((value) => !value)) throw new Error('canonical Unit');
