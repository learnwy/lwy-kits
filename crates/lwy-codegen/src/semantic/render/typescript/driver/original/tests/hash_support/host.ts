// H mechanism: actual emitted private cell and collection families, no Source witness.
import { Work, Store, ok } from '@learnwy/app-core/values';
import type { Call, HashKey } from '@learnwy/app-core/values';
import { Buffers, boolValueType, unitValueType } from '@learnwy/app-core/std';
import { bindGeneratedHostModuleV1 } from '@learnwy/app-core/runtime';
import type { GeneratedBindingLimitsV1, RegisteredPrivateHashV1 } from '@learnwy/app-core/runtime';
import { createLwyTypes, generated } from 'synthetic';

const boolean = { id: 'H.private.bool', revision: '1' };
const unit = { id: 'leaf/Unit', revision: '1' };
const map = { id: 'H.private.map', revision: '1' };
const set = { id: 'H.private.set', revision: '1' };
function value<T>(result: Call<T>): T {
  if (result.kind !== 'completed') throw new Error('Hash collection operation halted');
  return result.value;
}
function exercise(mode: 'ok' | 'missing' | 'replaced', key: HashKey) {
  const opened = Work.open({ funded: 100_000_000n, maxScopes: 128, maxDepth: 128, liveBytes: 100_000_000n, liveItems: 100_000n }, { cancelled: () => false, admit: () => true, released: () => undefined });
  if (opened.kind !== 'ok') throw new Error('Work open');
  const work = opened.value;
  const store = new Store(work, { nodes: 10_000n, edges: 10_000n, payloadBytes: 1_000_000n, references: 10_000n });
  const buffers = new Buffers(work, { outputBytes: 1_000_000n, references: 10_000n });
  if (store.register([boolValueType(boolean), unitValueType(unit), { ...map, derives: ['eq', 'hash'], shape: { kind: 'map', key: boolean, value: boolean } }, { ...set, derives: ['eq', 'hash'], shape: { kind: 'set', element: boolean } }]).kind !== 'ok') throw new Error('Store types');
  const limits: GeneratedBindingLimitsV1 = { entries: 6, frames: 24, contexts: 64, callbackTickets: 2, cleanupItems: 64, argumentOffers: 32, bindingBytes: 4_194_304n, completionAccess: { completion_reads: 2, final_report_reads: 2, views_per_read: 2 } };
  let cell: RegisteredPrivateHashV1<boolean> | undefined;
  const bound = bindGeneratedHostModuleV1({ work, store, buffers }, limits, binder => {
    const owners = createLwyTypes(binder, { types: { LType_S0: boolean, LType_S1: { type: map, maximum: 4n, key }, LType_S2: { type: set, maximum: 4n, key }, LSupport_S0: unit }, optionalFields: {}, optionalCases: {}, tupleNames: {} });
    if (owners.kind === 'err') return owners;
    const { representations: r, bindings: b } = owners.value;
    const metadata = (name: string) => ({ key: `H.${name}`, origin: 'H.fixture', profile: 'H.profile', contract: 'H.private' });
    const entries = generated.createModule(binder, { owners: owners.value, definitions: () => ({
      hashBool: metadata('hash'),
      cloneMap: { ...metadata('cloneMap'), arguments: [{ mode: 'borrow', representation: r.LType_S1.argumentRepresentation }], result: r.LType_S1 },
      releaseMap: { ...metadata('releaseMap'), arguments: [{ mode: 'own', representation: r.LType_S1.argumentRepresentation }], result: r.LSupport_S0 },
      cloneSet: { ...metadata('cloneSet'), arguments: [{ mode: 'borrow', representation: r.LType_S2.argumentRepresentation }], result: r.LType_S2 },
      releaseSet: { ...metadata('releaseSet'), arguments: [{ mode: 'own', representation: r.LType_S2.argumentRepresentation }], result: r.LSupport_S0 },
    }), helpers: () => ({}) });
    if (entries.kind === 'err') return entries;
    cell = entries.value.hashBool;
    if ('prepare' in cell || 'tryCall' in cell) throw new Error('Private cell exposed an offer');
    const plan = binder.arguments<readonly []>([]); if (plan.kind === 'err') return plan;
    const run = binder.leaf<readonly [], boolean>({ ...metadata('run'), arguments: [], result: r.LType_S0, helpers: [b.LType_S1.fromEntries, b.LType_S1.get, b.LType_S1.release, b.LType_S2.fromList, b.LType_S2.contains, b.LType_S2.release, b.LType_S0.not] }, plan.value, scope => {
      const from = scope.use(b.LType_S1.fromEntries); if (from.kind === 'err') return from;
      const get = scope.use(b.LType_S1.get); if (get.kind === 'err') return get;
      const dropMap = scope.use(b.LType_S1.release); if (dropMap.kind === 'err') return dropMap;
      const fromList = scope.use(b.LType_S2.fromList); if (fromList.kind === 'err') return fromList;
      const contains = scope.use(b.LType_S2.contains); if (contains.kind === 'err') return contains;
      const dropSet = scope.use(b.LType_S2.release); if (dropSet.kind === 'err') return dropSet;
      const not = scope.use(b.LType_S0.not); if (not.kind === 'err') return not;
      return ok(c => {
        const made = value(from.value(c, [[false, true], [true, false]]));
        if (made.kind !== 'ok') throw new Error('Map construction');
        if (value(get.value(c, made.value, false)) !== true || value(get.value(c, made.value, true)) !== false) throw new Error('Map key Hash');
        value(dropMap.value(c, made.value));
        const madeSet = value(fromList.value(c, [true, true]));
        if (madeSet.kind !== 'ok') throw new Error('Set construction');
        if (!value(contains.value(c, madeSet.value, true)) || value(contains.value(c, madeSet.value, false))) throw new Error('Set element Hash');
        value(dropSet.value(c, madeSet.value));
        return not.value(c, false); // The original parent context remains live after private activations.
      });
    });
    if (run.kind === 'err') return run;
    if (mode === 'missing') Reflect.deleteProperty(entries.value, 'hashBool');
    if (mode === 'replaced') Reflect.set(entries.value, 'hashBool', { compiler: entries.value.hashBool.compiler });
    return ok({ ...entries.value, run: run.value });
  });
  if (mode === 'ok') {
    if (bound.kind !== 'completed' || bound.value.kind !== 'ok') throw new Error('Generated private Hash factory did not bind');
    const module = bound.value.value;
    // @ts-expect-error Private cells are excluded from the actual host projection.
    if (module.entries.hashBool !== undefined) throw new Error('Hash appeared as a host entry');
    const offer = module.entries.run.prepare();
    if (offer.kind !== 'ok' || offer.value.kind !== 'completed') throw new Error('Host arguments');
    const result = module.call(module.entries.run, offer.value.value);
    if (result.kind !== 'ok' || result.value.kind !== 'completed' || result.value.value !== true) throw new Error('Real generated private compiler engine call');
    if (module.close().kind !== 'complete') throw new Error('Module retirement');
  } else if (bound.kind === 'completed' && bound.value.kind === 'ok') throw new Error(`Accepted ${mode} private cell`);
  if (buffers.close().kind !== 'ok' || store.close().kind !== 'ok') throw new Error('Memory retirement');
  const closed = work.close();
  if (closed.kind !== 'ok' || closed.value.liveBytes !== 0n || closed.value.liveItems !== 0n) throw new Error('Private Hash retained ownership');
}
for (const key of [{ low: 1n, high: 2n }, { low: 7n, high: 19n }]) exercise('ok', key);
exercise('missing', { low: 1n, high: 2n });
exercise('replaced', { low: 1n, high: 2n });
