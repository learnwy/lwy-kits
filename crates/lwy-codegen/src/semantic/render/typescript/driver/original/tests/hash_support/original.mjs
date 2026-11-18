// H original-memory mechanism; never an admitted LANG/Source or provider witness.
import assert from 'node:assert/strict';
import { completed, ok } from '@learnwy/app-core/values';
import { boolValueType, unitValueType } from '@learnwy/app-core/std';
import { createLwyTypes, generated } from 'synthetic';
import { originalModuleFixture } from './original-fixture.mjs';
const appRoot = process.argv[2];
const { endReadLease } = await import(`${appRoot}/dist/runtime/completion/read-arena.js`);
const success = result => { assert.equal(result.kind, 'ok'); return result.value; };
const returned = result => { assert.equal(result.kind, 'completed'); return result.value; };
const boolean = { id: 'H.original.bool', revision: '1' };
const unit = { id: 'leaf/Unit', revision: '1' };
const map = { id: 'H.original.map', revision: '1' };
const set = { id: 'H.original.set', revision: '1' };
let cell;
const state = originalModuleFixture((binder, inputType, { memory }) => {
  success(memory.store.register([boolValueType(boolean), unitValueType(unit), { ...map, derives: ['eq', 'hash'], shape: { kind: 'map', key: boolean, value: boolean } }, { ...set, derives: ['eq', 'hash'], shape: { kind: 'set', element: boolean } }]));
  const owners = success(createLwyTypes(binder, { types: { LType_S0: boolean, LType_S1: { type: map, maximum: 4n, key: { low: 3n, high: 7n } }, LType_S2: { type: set, maximum: 4n, key: { low: 3n, high: 7n } }, LSupport_S0: unit }, optionalFields: {}, optionalCases: {}, tupleNames: {} }));
  const { representations: r, bindings: b } = owners;
  const metadata = name => ({ key: `H.original.${name}`, origin: 'H.fixture', profile: 'H.profile', contract: 'H.private' });
  const entries = success(generated.createModule(binder, { owners, definitions: () => ({
    hashBool: metadata('hash'),
    cloneMap: { ...metadata('cloneMap'), arguments: [{ mode: 'borrow', representation: r.LType_S1.argumentRepresentation }], result: r.LType_S1 },
    releaseMap: { ...metadata('releaseMap'), arguments: [{ mode: 'own', representation: r.LType_S1.argumentRepresentation }], result: r.LSupport_S0 },
    cloneSet: { ...metadata('cloneSet'), arguments: [{ mode: 'borrow', representation: r.LType_S2.argumentRepresentation }], result: r.LType_S2 },
    releaseSet: { ...metadata('releaseSet'), arguments: [{ mode: 'own', representation: r.LType_S2.argumentRepresentation }], result: r.LSupport_S0 },
  }), helpers: () => ({}) }));
  cell = entries.hashBool;
  assert.equal('prepare' in cell, false);
  assert.equal('tryCall' in cell, false);
  const bytes = success(binder.bytes(inputType));
  const args = [{ mode: 'own', representation: bytes.argumentRepresentation }];
  const entry = success(binder.leaf({ ...metadata('entry'), arguments: args, result: bytes, helpers: [b.LType_S1.fromEntries, b.LType_S1.get, b.LType_S1.release, b.LType_S2.fromList, b.LType_S2.contains, b.LType_S2.release] }, success(binder.arguments(args)), scope => {
    const use = helper => success(scope.use(helper));
    const makeMap = use(b.LType_S1.fromEntries), get = use(b.LType_S1.get), dropMap = use(b.LType_S1.release);
    const makeSet = use(b.LType_S2.fromList), contains = use(b.LType_S2.contains), dropSet = use(b.LType_S2.release);
    return ok((c, input) => {
      const actualMap = success(returned(makeMap(c, [[true, false]])));
      assert.equal(returned(get(c, actualMap, true)), false);
      const actualSet = success(returned(makeSet(c, [false, true])));
      assert.equal(returned(contains(c, actualSet, true)), true);
      returned(dropMap(c, actualMap));
      returned(dropSet(c, actualSet));
      return completed(input);
    });
  }));
  return ok({ ...entries, entry });
}, { entries: 6, contexts: 24, cleanupItems: 32 });
assert.equal(state.entries.hashBool, cell);
assert.equal(state.module.frameFactory(cell).error, 'missing_binding');
assert.equal(state.module.bindRoot(cell, state.binding).error, 'missing_binding');
const call = state.start(state.input());
returned(state.root.calls.enqueue(call.frame.frame.id));
returned(state.root.calls.poll(1n));
assert.deepEqual(state.module.occurrences(cell, state.root.calls.context), []);
assert.ok(call.frame.result);
assert.equal(state.root.completeOwnedResult(call.run, call.frame.result), 'committed');
assert.equal(state.root.publish(call.run), true);
const read = success(state.root.read(state.root.inbox, state.root.completionReference));
success(endReadLease('completion', read));
success(state.root.release(state.root.inbox, state.root.completionReference));
state.finish();
