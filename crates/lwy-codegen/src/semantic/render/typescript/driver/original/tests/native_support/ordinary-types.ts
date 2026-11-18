// Type-check actual ordinary public declarations; runtime behavior is covered by emitted hosts.
import type { Call } from '@learnwy/app-core/values';
import type { CallContextV1, DebugLimitsV1 } from '@learnwy/app-core/runtime';
import type { Text, ResultValue } from '@learnwy/app-core/std';
import type { lwy_LType_S0_compare, lwy_LType_S0_debug } from 'synthetic/generated';
import type { LSupport_S0 as Order, LSupport_S1 as Limits, LSupport_S3 as SizeError } from 'synthetic/lwy-support';

type Equal<A, B> = (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2) ? true : false;
type Assert<T extends true> = T;
export type OrdinaryNativeContract = [
  Assert<Equal<Parameters<typeof lwy_LType_S0_compare>, [CallContextV1, boolean, boolean]>>,
  Assert<Equal<ReturnType<typeof lwy_LType_S0_compare>, Call<Order>>>,
  Assert<Equal<Parameters<typeof lwy_LType_S0_debug>, [CallContextV1, boolean, Limits]>>,
  Assert<Equal<ReturnType<typeof lwy_LType_S0_debug>, Call<ResultValue<Text, SizeError>>>>,
  Assert<Equal<DebugLimitsV1 extends Limits ? true : false, false>>,
];
