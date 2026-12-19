// Consume actual generated Source Presence bodies using normal APP host owners.
import { Work, Store, UNIT } from '@learnwy/app-core/values';
import { Absence, PrimitiveValues, Buffers, boolValueType, unitValueType } from '@learnwy/app-core/std';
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
const boolean = { id: 'H.bool', revision: '1' };
const unit = { id: 'H.unit', revision: '1' };
const presence = { id: 'H.presence', revision: '1' };
if (store.register([
  boolValueType(boolean), unitValueType(unit),
  { ...presence, shape: { kind: 'sum', cases: [{ name: 'absent', members: [] }, { name: 'present', members: [boolean] }] }, derives: [] },
]).kind !== 'ok') throw new Error('Types did not register');
const limits: GeneratedBindingLimitsV1 = {
  entries: 8, frames: 8, contexts: 16, callbackTickets: 2, cleanupItems: 8,
  argumentOffers: 8, bindingBytes: 524_288n,
  completionAccess: { completion_reads: 2, final_report_reads: 2, views_per_read: 2 },
};
const bound = bindGeneratedHostModuleV1({ work, store, buffers }, limits, (binder) => {
  const owners = createLwyTypes(binder, {
    types: { LType_S0: boolean, LType_S1: presence, LType_S2: unit }, optionalFields: {}, optionalCases: {}, tupleNames: {},
  });
  if (owners.kind === 'err') return owners;
  return generated.createModule(binder, {
    owners: owners.value,
    definitions: (representations) => ({
      absent: {
        key: 'H.absent', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body',
        arguments: [], result: representations.LType_S1,
      },
      present: {
        key: 'H.present', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body',
        arguments: [{ mode: 'borrow', representation: representations.LType_S0.argumentRepresentation }], result: representations.LType_S1,
      },
      cloneValue: {
        key: 'H.clone', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body',
        arguments: [{ mode: 'borrow', representation: representations.LType_S1.argumentRepresentation }], result: representations.LType_S1,
      },
      releaseValue: {
        key: 'H.release', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body',
        arguments: [{ mode: 'own', representation: representations.LType_S1.argumentRepresentation }], result: representations.LType_S2,
      },
    }),
    helpers: () => ({}),
  });
});
if (bound.kind !== 'completed' || bound.value.kind !== 'ok') throw new Error('Module did not bind');
const module = bound.value.value;
const absent = module.entries.absent.prepare();
if (absent.kind !== 'ok' || absent.value.kind !== 'completed') throw new Error('Absent offer failed');
const absentResult = module.call(module.entries.absent, absent.value.value);
if (absentResult.kind !== 'ok' || absentResult.value.kind !== 'completed') throw new Error('Absent call failed');
const empty = absentResult.value.value;
const values = new Absence<boolean, 'presence'>(work, store, presence, 'presence');
const emptyView = values.project(empty);
if (emptyView.kind !== 'completed' || emptyView.value !== undefined) throw new Error('Absent branch changed');
const present = module.entries.present.prepare(true);
if (present.kind !== 'ok' || present.value.kind !== 'completed') throw new Error('Present offer failed');
const presentResult = module.call(module.entries.present, present.value.value);
if (presentResult.kind !== 'ok' || presentResult.value.kind !== 'completed') throw new Error('Present call failed');
const value = presentResult.value.value;
const valueView = values.project(value);
if (valueView.kind !== 'completed' || valueView.value === undefined) throw new Error('Present branch changed');
const payload = PrimitiveValues.boolean(work, store, boolean).read(valueView.value);
if (payload.kind !== 'completed' || payload.value !== true) throw new Error('Present payload changed');
if (store.release(valueView.value).kind !== 'ok') throw new Error('Payload did not release');
if (module.call(module.entries.present, present.value.value).kind !== 'err') throw new Error('Consumed offer accepted');
const cloned = module.entries.cloneValue.prepare(value);
if (cloned.kind !== 'ok' || cloned.value.kind !== 'completed') throw new Error('Clone offer failed');
const cloneResult = module.call(module.entries.cloneValue, cloned.value.value);
if (cloneResult.kind !== 'ok' || cloneResult.value.kind !== 'completed') throw new Error('Clone failed');
const cloneView = values.project(cloneResult.value.value);
if (cloneView.kind !== 'completed' || cloneView.value === undefined) throw new Error('Clone lost the present branch');
const clonePayload = PrimitiveValues.boolean(work, store, boolean).read(cloneView.value);
if (clonePayload.kind !== 'completed' || clonePayload.value !== true) throw new Error('Clone changed the Boolean payload');
if (store.release(cloneView.value).kind !== 'ok') throw new Error('Clone payload did not release');
for (const root of [empty, value, cloneResult.value.value]) {
  const offered = module.entries.releaseValue.prepare(root);
  if (offered.kind !== 'ok' || offered.value.kind !== 'completed') throw new Error('Release offer failed');
  const result = module.call(module.entries.releaseValue, offered.value.value);
  if (result.kind !== 'ok' || result.value.kind !== 'completed' || result.value.value !== UNIT) throw new Error('Release did not return Unit');
  if (module.entries.releaseValue.retire(root).kind !== 'err') throw new Error('Released root accepted twice');
}
if (module.close().kind !== 'complete') throw new Error('Module did not retire');
if (module.entries.absent.prepare().kind !== 'err') throw new Error('Retired entry accepted');
if (buffers.close().kind !== 'ok' || store.close().kind !== 'ok') throw new Error('Memory owners did not close');
const closed = work.close();
if (closed.kind !== 'ok' || closed.value.liveBytes !== 0n || closed.value.liveItems !== 0n) throw new Error('Live ownership remained');
