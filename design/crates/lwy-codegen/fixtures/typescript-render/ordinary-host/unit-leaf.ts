// The generated package supplies the actual zero-argument Unit body.
import { Work, Store, UNIT, ok } from '@learnwy/app-core/values';
import { Buffers, unitValueType } from '@learnwy/app-core/std';
import { bindGeneratedHostModuleV1 } from '@learnwy/app-core/runtime';
import type { GeneratedBindingLimitsV1 } from '@learnwy/app-core/runtime';
import { createLwyTypes, generated } from 'synthetic';

const opened = Work.open(
  { funded: 10_000_000n, maxScopes: 16, maxDepth: 64, liveBytes: 10_000_000n, liveItems: 100_000n },
  { cancelled: () => false, admit: () => true, released: () => undefined },
);
if (opened.kind !== 'ok') throw new Error('Work did not open');
const work = opened.value;
const store = new Store(work, { nodes: 1000n, edges: 1000n, payloadBytes: 100_000n, references: 1000n });
const buffers = new Buffers(work, { outputBytes: 100_000n, references: 1000n });
const unit = { id: 'H.unit', revision: '1' };
if (store.register([unitValueType(unit)]).kind !== 'ok') throw new Error('Unit did not register');
const limits: GeneratedBindingLimitsV1 = {
  entries: 4, frames: 2, contexts: 4, callbackTickets: 2, cleanupItems: 4,
  argumentOffers: 2, bindingBytes: 262_144n,
  completionAccess: { completion_reads: 2, final_report_reads: 2, views_per_read: 2 },
};
const bound = bindGeneratedHostModuleV1({ work, store, buffers }, limits, (binder) => {
  const owners = createLwyTypes(binder, {
    types: { LType_S0: unit }, optionalFields: {}, optionalCases: {}, tupleNames: {},
  });
  if (owners.kind === 'err') return owners;
  const first = generated.createModule(binder, {
    owners: owners.value,
    definitions: (representations) => ({
      makeUnit: {
        key: 'H.makeUnit', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body',
        arguments: [], result: representations.LType_S0,
      },
    }),
    helpers: () => ({}),
  });
  if (first.kind === 'err') return first;
  const second = generated.createSecondModule(binder, {
    owners: owners.value, definitions: () => ({}), helpers: () => ({}),
  });
  return second.kind === 'err' ? second : ok({ ...first.value, ...second.value });
});
if (bound.kind !== 'completed' || bound.value.kind !== 'ok') throw new Error('Module did not bind');
const module = bound.value.value;
const entry = module.entries.makeUnit;
const offered = entry.prepare();
if (offered.kind !== 'ok' || offered.value.kind !== 'completed') throw new Error('Offer did not prepare');
const result = module.call(entry, offered.value.value);
if (result.kind !== 'ok' || result.value.kind !== 'completed' || result.value.value !== UNIT) {
  throw new Error('Unit constructor did not return canonical Unit');
}
if (module.call(entry, offered.value.value).kind !== 'err') throw new Error('A consumed offer was accepted');
if (module.close().kind !== 'complete') throw new Error('Module did not retire');
if (entry.prepare().kind !== 'err') throw new Error('A retired module accepted arguments');
if (buffers.close().kind !== 'ok' || store.close().kind !== 'ok') throw new Error('Memory owners did not close');
const closed = work.close();
if (closed.kind !== 'ok' || closed.value.liveBytes !== 0n || closed.value.liveItems !== 0n) {
  throw new Error('Unit calls left live ownership');
}
