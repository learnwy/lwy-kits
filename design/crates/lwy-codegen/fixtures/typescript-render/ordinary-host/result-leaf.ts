// Emitted stored Source Result constructors use the original registered Store type.
import { Work, Store, UNIT } from '@learnwy/app-core/values';
import { Results, PrimitiveValues, Buffers, boolValueType, unitValueType } from '@learnwy/app-core/std';
import { bindGeneratedHostModuleV1 } from '@learnwy/app-core/runtime';
import type { GeneratedBindingLimitsV1, GeneratedHostLeafV1 } from '@learnwy/app-core/runtime';
import { createLwyTypes, generated } from 'synthetic';
const opened = Work.open(
  { funded: 100_000_000n, maxScopes: 64, maxDepth: 64, liveBytes: 100_000_000n, liveItems: 100_000n },
  { cancelled: () => false, admit: () => true, released: () => undefined },
);
if (opened.kind !== 'ok') throw new Error('Work did not open');
const work = opened.value;
const store = new Store(work, { nodes: 1000n, edges: 1000n, payloadBytes: 100_000n, references: 1000n });
const buffers = new Buffers(work, { outputBytes: 100_000n, references: 1000n });
const boolean = { id: 'H.bool', revision: '1' };
const unit = { id: 'H.unit', revision: '1' };
const resultType = { id: 'H.resultType', revision: '1' };
if (store.register([
  boolValueType(boolean), unitValueType(unit),
  { ...resultType, shape: { kind: 'sum', cases: [
    { name: 'ok', members: [boolean] }, { name: 'err', members: [boolean] },
  ] }, derives: [] },
]).kind !== 'ok') throw new Error('Types did not register');
const limits: GeneratedBindingLimitsV1 = {
  entries: 12, frames: 16, contexts: 32, callbackTickets: 2, cleanupItems: 16,
  argumentOffers: 16, bindingBytes: 2_097_152n,
  completionAccess: { completion_reads: 2, final_report_reads: 2, views_per_read: 2 },
};
const bound = bindGeneratedHostModuleV1({ work, store, buffers }, limits, (binder) => {
  const owners = createLwyTypes(binder, {
    types: { LType_S0: boolean, LType_S1: resultType, LType_S2: unit }, optionalFields: {}, optionalCases: {}, tupleNames: {},
  });
  if (owners.kind === 'err') return owners;
  return generated.createModule(binder, {
    owners: owners.value,
    definitions: (representations) => ({
      ok: { key: 'H.success', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [{ mode: 'borrow', representation: representations.LType_S0.argumentRepresentation }], result: representations.LType_S1 },
      err: { key: 'H.failure', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [{ mode: 'borrow', representation: representations.LType_S0.argumentRepresentation }], result: representations.LType_S1 },
      cloneValue: { key: 'H.clone', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [{ mode: 'borrow', representation: representations.LType_S1.argumentRepresentation }], result: representations.LType_S1 },
      releaseValue: { key: 'H.release', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [{ mode: 'own', representation: representations.LType_S1.argumentRepresentation }], result: representations.LType_S2 },
    }),
    helpers: () => ({}),
  });
});
if (bound.kind !== 'completed' || bound.value.kind !== 'ok') throw new Error('Module did not bind');
const module = bound.value.value;
function invoke<A extends readonly unknown[], R>(entry: GeneratedHostLeafV1<A, R>, ...args: A): R {
  const offered = entry.prepare(...args);
  if (offered.kind !== 'ok' || offered.value.kind !== 'completed') throw new Error('Arguments failed');
  const result = module.call(entry, offered.value.value);
  if (result.kind !== 'ok' || result.value.kind !== 'completed') throw new Error('Call failed');
  if (module.call(entry, offered.value.value).kind !== 'err') throw new Error('Consumed offer accepted');
  return result.value.value;
}
const values = [invoke(module.entries.ok, true), invoke(module.entries.err, false)];
const sums = new Results<boolean, boolean>(work, store, resultType);
for (const [index, value] of values.entries()) {
  const projected = sums.project(value);
  if (projected.kind !== 'completed' || projected.value.kind !== (index === 0 ? 'ok' : 'err')) throw new Error('Result branch changed');
  const root = projected.value.kind === 'ok' ? projected.value.value : projected.value.error;
  const read = PrimitiveValues.boolean(work, store, boolean).read(root);
  if (read.kind !== 'completed' || read.value !== (index === 0)) throw new Error('Result payload changed');
  if (store.release(root).kind !== 'ok') throw new Error('Payload did not release');
}
if (new Set(values).size !== values.length) throw new Error('Constructors reused a nominal lease');
const first = values[0];
if (first === undefined) throw new Error('Success result missing');
const cloned = invoke(module.entries.cloneValue, first);
const clonedView = sums.project(cloned);
if (clonedView.kind !== 'completed' || clonedView.value.kind !== 'ok') throw new Error('Clone changed the Result branch');
const clonedPayload = PrimitiveValues.boolean(work, store, boolean).read(clonedView.value.value);
if (clonedPayload.kind !== 'completed' || clonedPayload.value !== true) throw new Error('Clone changed the Result payload');
if (store.release(clonedView.value.value).kind !== 'ok') throw new Error('Clone payload did not release');
for (const value of [...values, cloned]) {
  if (invoke(module.entries.releaseValue, value) !== UNIT) throw new Error('Release did not return Unit');
  if (module.entries.releaseValue.retire(value).kind !== 'err') throw new Error('Released lease accepted twice');
}
if (module.close().kind !== 'complete') throw new Error('Module did not retire');
if (module.entries.ok.prepare(true).kind !== 'err') throw new Error('Retired entry accepted');
if (buffers.close().kind !== 'ok' || store.close().kind !== 'ok') throw new Error('Memory owners did not close');
const closed = work.close();
if (closed.kind !== 'ok' || closed.value.liveBytes !== 0n || closed.value.liveItems !== 0n) throw new Error('Live ownership remained');
