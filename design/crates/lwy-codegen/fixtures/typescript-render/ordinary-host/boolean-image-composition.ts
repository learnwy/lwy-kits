// Actual ordinary scalar declarations compose with a real public generated factory.
import type * as Ordinary from 'ordinary/types';
import type * as Values from '@learnwy/app-core/values';
import type * as Standard from '@learnwy/app-core/std';
import { Work, Store, ok } from '@learnwy/app-core/values';
import { Buffers, boolValueType } from '@learnwy/app-core/std';
import { bindGeneratedHostModuleV1 } from '@learnwy/app-core/runtime';
import type { GeneratedBindingLimitsV1 } from '@learnwy/app-core/runtime';
import { createLwyTypes, generated } from 'synthetic';
const { createModule, createSecondModule } = generated;
type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
type Assert<T extends true> = T;
const scalarContracts: [
  Assert<Same<Ordinary.LType_S0, boolean>>,
  Assert<Same<Ordinary.LType_S1, Values.Unit>>,
  Assert<Same<Ordinary.LType_S2, never>>,
  Assert<Same<Ordinary.LType_S3, Values.Integer<'Int8'>>>,
  Assert<Same<Ordinary.LType_S4, Values.Integer<'Int16'>>>,
  Assert<Same<Ordinary.LType_S5, Values.Integer<'Int32'>>>,
  Assert<Same<Ordinary.LType_S6, Values.Integer<'Int64'>>>,
  Assert<Same<Ordinary.LType_S7, Values.Integer<'UInt8'>>>,
  Assert<Same<Ordinary.LType_S8, Values.Integer<'UInt16'>>>,
  Assert<Same<Ordinary.LType_S9, Values.Integer<'UInt32'>>>,
  Assert<Same<Ordinary.LType_S10, Values.Integer<'UInt64'>>>,
  Assert<Same<Ordinary.LType_S11, Standard.Binary<32>>>,
  Assert<Same<Ordinary.LType_S12, Standard.Binary<64>>>,
  Assert<Same<Ordinary.LType_S13, Standard.BigIntValue>>,
  Assert<Same<Ordinary.LType_S14, Standard.Decimal>>,
  Assert<Same<Ordinary.LType_S15, Values.Scalar>>,
  Assert<Same<Ordinary.LType_S16, Standard.Text>>,
  Assert<Same<Ordinary.LType_S17, Standard.Bytes>>,
  Assert<Same<Ordinary.LType_S18, Standard.Regex>>,
  Assert<Same<Ordinary.LType_S19, Values.Duration>>,
  Assert<Same<Ordinary.LType_S20, Standard.Json>>,
] = [true, true, true, true, true, true, true, true, true, true, true,
     true, true, true, true, true, true, true, true, true, true];
if (scalarContracts.some((contract) => !contract)) throw new Error('Scalar images differ from APP');

const opened = Work.open(
  { funded: 10_000_000n, maxScopes: 16, maxDepth: 64, liveBytes: 10_000_000n, liveItems: 100_000n },
  { cancelled: () => false, admit: () => true, released: () => undefined },
);
if (opened.kind === 'err') throw new Error('Work did not open');
const work = opened.value;
const store = new Store(work, { nodes: 1000n, edges: 1000n, payloadBytes: 100_000n, references: 1000n });
const buffers = new Buffers(work, { outputBytes: 100_000n, references: 1000n });
const boolean = { id: 'H.boolean', revision: '1' };
if (store.register([boolValueType(boolean)]).kind !== 'ok') throw new Error('Boolean type did not register');
const limits: GeneratedBindingLimitsV1 = {
  entries: 4, frames: 2, contexts: 4, callbackTickets: 2, cleanupItems: 4,
  argumentOffers: 2, bindingBytes: 262_144n,
  completionAccess: { completion_reads: 2, final_report_reads: 2, views_per_read: 2 },
};
const bound = bindGeneratedHostModuleV1({ work, store, buffers }, limits, (binder) => {
  const owners = createLwyTypes(binder, {
    types: { LType_S0: boolean }, optionalFields: {}, optionalCases: {}, tupleNames: {},
  });
  if (owners.kind === 'err') return owners;
  const first = createModule(binder, {
    owners: owners.value,
    definitions: (representations) => ({
      equalBool: {
        key: 'H.equalBool', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body',
        arguments: [
          { mode: 'borrow', representation: representations.LType_S0.argumentRepresentation },
          { mode: 'borrow', representation: representations.LType_S0.argumentRepresentation },
        ],
        result: representations.LType_S0,
      },
    }),
    helpers: () => ({}),
  });
  if (first.kind === 'err') return first;
  const second = createSecondModule(binder, {
    owners: owners.value, definitions: () => ({}), helpers: () => ({}),
  });
  return second.kind === 'err' ? second : ok({ ...first.value, ...second.value });
});
if (bound.kind !== 'completed' || bound.value.kind !== 'ok') throw new Error('Generated module did not bind');
const module = bound.value.value;
const entry = module.entries.equalBool;
for (const [left, right, expected] of [[true, true, true], [true, false, false]] as const) {
  const ordinaryLeft: Ordinary.LType_S0 = left;
  const ordinaryRight: Ordinary.LType_S0 = right;
  const offered = entry.prepare(ordinaryLeft, ordinaryRight);
  if (offered.kind !== 'ok' || offered.value.kind !== 'completed') throw new Error('Arguments did not prepare');
  const result = module.call(entry, offered.value.value);
  if (result.kind !== 'ok' || result.value.kind !== 'completed' || result.value.value !== expected) {
    throw new Error('Generated equality returned the wrong value');
  }
  const ordinaryResult: Ordinary.LType_S0 = result.value.value;
  if (ordinaryResult !== expected) throw new Error('Generated result did not retain the ordinary image');
  // The useful call succeeded before checking that its one-shot offer is stale.
  if (module.call(entry, offered.value.value).kind !== 'err') throw new Error('A consumed offer was accepted');
}
if (module.close().kind !== 'complete') throw new Error('Generated module did not retire');
if (entry.prepare(true, true).kind !== 'err') throw new Error('A retired module accepted arguments');
if (buffers.close().kind !== 'ok' || store.close().kind !== 'ok') throw new Error('Memory owners did not close');
const closed = work.close();
if (closed.kind !== 'ok' || closed.value.liveBytes !== 0n || closed.value.liveItems !== 0n) {
  throw new Error('Generated calls left live ownership');
}
