// All six emitted nominal Outcome constructors use the original registered Store type.
import { Work, Store, UNIT, completed, ok } from '@learnwy/app-core/values';
import { Buffers, boolValueType, unitValueType } from '@learnwy/app-core/std';
import { bindGeneratedHostModuleV1 } from '@learnwy/app-core/runtime';
import type { CallContextV1, GeneratedBindingLimitsV1, GeneratedHostLeafV1, LeafBodyDefinitionV1 } from '@learnwy/app-core/runtime';
import { createLwyTypes, generated, lwyTypes } from 'synthetic';
type OutcomeValue = lwyTypes.LType_S1;
const opened = Work.open(
  { funded: 100_000_000n, maxScopes: 64, maxDepth: 64, liveBytes: 100_000_000n, liveItems: 200_000n },
  { cancelled: () => false, admit: () => true, released: () => undefined },
);
if (opened.kind !== 'ok') throw new Error('Work did not open');
const work = opened.value;
const store = new Store(work, { nodes: 1000n, edges: 1000n, payloadBytes: 100_000n, references: 1000n });
const buffers = new Buffers(work, { outputBytes: 100_000n, references: 1000n });
const boolean = { id: 'H.bool', revision: '1' };
const unit = { id: 'H.unit', revision: '1' };
const outcome = { id: 'H.outcome', revision: '1' };
if (store.register([
  boolValueType(boolean), unitValueType(unit),
  { ...outcome, shape: { kind: 'sum', cases: [
    { name: 'success', members: [boolean] }, { name: 'failure', members: [boolean] },
    { name: 'denied', members: [] }, { name: 'cancelled', members: [] },
    { name: 'deadline', members: [] }, { name: 'unavailable', members: [] },
  ] }, derives: [] },
]).kind !== 'ok') throw new Error('Types did not register');
const limits: GeneratedBindingLimitsV1 = {
  // 29 real calls include observations, their causal negatives and every release.
  // The public reservation formula plus leaf storage exceeds 100k managed items.
  // Nine published roots plus nine real own-transfer targets need 18 nominal rows.
  entries: 16, frames: 32, contexts: 64, callbackTickets: 2, cleanupItems: 20,
  argumentOffers: 32, bindingBytes: 4_194_304n,
  completionAccess: { completion_reads: 2, final_report_reads: 2, views_per_read: 2 },
};
const bound = bindGeneratedHostModuleV1({ work, store, buffers }, limits, (binder) => {
  const owners = createLwyTypes(binder, {
    types: { LType_S0: boolean, LType_S1: outcome, LType_S2: unit }, optionalFields: {}, optionalCases: {}, tupleNames: {},
  });
  if (owners.kind === 'err') return owners;
  const emitted = generated.createModule(binder, {
    owners: owners.value,
    definitions: (representations) => ({
      success: { key: 'H.success', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [{ mode: 'borrow', representation: representations.LType_S0.argumentRepresentation }], result: representations.LType_S1 },
      failure: { key: 'H.failure', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [{ mode: 'borrow', representation: representations.LType_S0.argumentRepresentation }], result: representations.LType_S1 },
      denied: { key: 'H.denied', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [], result: representations.LType_S1 },
      cancelled: { key: 'H.cancelled', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [], result: representations.LType_S1 },
      deadline: { key: 'H.deadline', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [], result: representations.LType_S1 },
      unavailable: { key: 'H.unavailable', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [], result: representations.LType_S1 },
      cloneValue: { key: 'H.clone', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [{ mode: 'borrow', representation: representations.LType_S1.argumentRepresentation }], result: representations.LType_S1 },
      releaseValue: { key: 'H.release', origin: 'H.fixture', profile: 'H.profile', contract: 'H.body', arguments: [{ mode: 'own', representation: representations.LType_S1.argumentRepresentation }], result: representations.LType_S2 },
    }),
    helpers: () => ({}),
  });
  if (emitted.kind === 'err') return emitted;
  // Handwritten H observers only inspect results of the emitted constructors.
  // Actual scoped public helpers retain the private nominal root boundary.
  const nominal = owners.value.bindings.LType_S1;
  const successCase = nominal.case(0);
  if (successCase.kind === 'err') return successCase;
  const failureCase = nominal.case(1);
  if (failureCase.kind === 'err') return failureCase;
  const successField = successCase.value.field(0);
  if (successField.kind === 'err') return successField;
  const failureField = failureCase.value.field(0);
  if (failureField.kind === 'err') return failureField;
  const observer = (key: string, expectedTag: number, expectedPayload: boolean | undefined) => {
    const definition: LeafBodyDefinitionV1<readonly [OutcomeValue], boolean> = {
      key, origin: 'H.observer', profile: 'H.profile', contract: 'H.observer',
      arguments: [{ mode: 'borrow', representation: owners.value.representations.LType_S1.argumentRepresentation }],
      result: owners.value.representations.LType_S0,
      helpers: [nominal.tag, successField.value, failureField.value],
    };
    const plan = binder.arguments(definition.arguments);
    if (plan.kind === 'err') return plan;
    return binder.leaf<readonly [OutcomeValue], boolean>(definition, plan.value, (scope) => {
      const tag = scope.use(nominal.tag);
      if (tag.kind === 'err') return tag;
      const success = scope.use(successField.value);
      if (success.kind === 'err') return success;
      const failure = scope.use(failureField.value);
      if (failure.kind === 'err') return failure;
      return ok((context: CallContextV1, value: OutcomeValue) => {
        const actual = tag.value(context, value);
        if (actual.kind === 'halted') return actual;
        if (actual.value !== expectedTag) return completed(false);
        if (expectedPayload === undefined) return completed(true);
        const payload = expectedTag === 0 ? success.value(context, value) : failure.value(context, value);
        if (payload.kind === 'halted') return payload;
        return completed(payload.value.kind === 'ok' && payload.value.value === expectedPayload);
      });
    });
  };
  const success = observer('H.observeSuccess', 0, true);
  if (success.kind === 'err') return success;
  const failure = observer('H.observeFailure', 1, false);
  if (failure.kind === 'err') return failure;
  const denied = observer('H.observeDenied', 2, undefined);
  if (denied.kind === 'err') return denied;
  const cancelled = observer('H.observeCancelled', 3, undefined);
  if (cancelled.kind === 'err') return cancelled;
  const deadline = observer('H.observeDeadline', 4, undefined);
  if (deadline.kind === 'err') return deadline;
  const unavailable = observer('H.observeUnavailable', 5, undefined);
  if (unavailable.kind === 'err') return unavailable;
  return ok({ ...emitted.value, observeSuccess: success.value, observeFailure: failure.value,
    observeDenied: denied.value, observeCancelled: cancelled.value, observeDeadline: deadline.value,
    observeUnavailable: unavailable.value });
});
if (bound.kind !== 'completed') throw new Error(`Module binding halted: ${work.report().stop}`);
if (bound.value.kind !== 'ok') throw new Error(`Module binding rejected: ${bound.value.error}`);
const module = bound.value.value;
function invoke<A extends readonly unknown[], R>(entry: GeneratedHostLeafV1<A, R>, ...args: A): R {
  const offered = entry.prepare(...args);
  if (offered.kind !== 'ok' || offered.value.kind !== 'completed') throw new Error('Arguments failed');
  const result = module.call(entry, offered.value.value);
  if (result.kind !== 'ok' || result.value.kind !== 'completed') throw new Error('Call failed');
  if (module.call(entry, offered.value.value).kind !== 'err') throw new Error('Consumed offer accepted');
  return result.value.value;
}
const values = [invoke(module.entries.success, true), invoke(module.entries.failure, false),
  invoke(module.entries.denied), invoke(module.entries.cancelled), invoke(module.entries.deadline), invoke(module.entries.unavailable)] as const;
for (const [observer, value] of [
  [module.entries.observeSuccess, values[0]], [module.entries.observeFailure, values[1]],
  [module.entries.observeDenied, values[2]], [module.entries.observeCancelled, values[3]],
  [module.entries.observeDeadline, values[4]], [module.entries.observeUnavailable, values[5]],
] as const) {
  if (!invoke(observer, value)) throw new Error('Outcome variant or payload changed');
}
if (new Set(values).size !== values.length) throw new Error('Constructors reused a nominal lease');
const first = values[0];
if (first === undefined) throw new Error('Success result missing');
const cloned = invoke(module.entries.cloneValue, first);
if (!invoke(module.entries.observeSuccess, cloned)) throw new Error('Clone changed success(true)');
if (invoke(module.entries.observeFailure, values[0]) || invoke(module.entries.observeSuccess, values[1])) throw new Error('Observer accepted a different variant');
const wrongSuccess = invoke(module.entries.success, false);
const wrongFailure = invoke(module.entries.failure, true);
if (invoke(module.entries.observeSuccess, wrongSuccess) || invoke(module.entries.observeFailure, wrongFailure)) throw new Error('Observer ignored the actual payload');
for (const value of [...values, cloned, wrongSuccess, wrongFailure]) {
  if (invoke(module.entries.releaseValue, value) !== UNIT) throw new Error('Release did not return Unit');
  if (module.entries.releaseValue.retire(value).kind !== 'err') throw new Error('Released lease accepted twice');
}
if (module.close().kind !== 'complete') throw new Error('Module did not retire');
if (module.entries.denied.prepare().kind !== 'err') throw new Error('Retired entry accepted');
if (buffers.close().kind !== 'ok' || store.close().kind !== 'ok') throw new Error('Memory owners did not close');
const closed = work.close();
if (closed.kind !== 'ok' || closed.value.liveBytes !== 0n || closed.value.liveItems !== 0n) throw new Error('Live ownership remained');
