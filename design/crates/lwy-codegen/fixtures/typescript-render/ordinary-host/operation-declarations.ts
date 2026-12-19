// H observation of actual emitted declarations only; no Source/native body is supplied.
import type { makeUnit, equalBool } from 'synthetic/fixture';
import type { Call, Unit } from '@learnwy/app-core/values';
import type { CallContextV1 } from '@learnwy/app-core/runtime';

// @ts-expect-error Compiler-private Hash must not become a package export.
import type { hashBool } from 'synthetic/fixture';

type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
type Assert<T extends true> = T;
const checked: [
  Assert<Same<Parameters<typeof makeUnit>, [CallContextV1]>>,
  Assert<Same<ReturnType<typeof makeUnit>, Call<Unit>>>,
  Assert<Same<Parameters<typeof equalBool>, [CallContextV1, boolean, boolean]>>,
  Assert<Same<ReturnType<typeof equalBool>, Call<boolean>>>,
] = [true, true, true, true];

if (checked.some((value) => !value)) throw new Error('declaration contract');
