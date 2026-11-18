// H original-memory composition adapted from accepted APP43638589; no admitted Source or provider claim.
const appRoot=process.argv[2];if(!appRoot)throw new Error('immutable APP root is required');
import assert from 'node:assert/strict';
import { bufferValueType } from '@learnwy/app-core/std';
const { CompletionCoordinator }=await import(`${appRoot}/dist/runtime/source-machine/completion-coordinator.js`);
const { OriginalModule }=await import(`${appRoot}/dist/runtime/generated-module/original-module.js`);
const { OriginalRootBinding }=await import(`${appRoot}/dist/runtime/generated-module/original-root-binding.js`);
const { NativeRetirementOwner }=await import(`${appRoot}/dist/runtime/generated-module/native-retirement.js`);
const { completionPresentation }=await import(`${appRoot}/dist/runtime/generated-module/completion-views.js`);
const { finalReportPresentation }=await import(`${appRoot}/dist/runtime/generated-module/final-report-views.js`);
const { endReadLease }=await import(`${appRoot}/dist/runtime/completion/read-arena.js`);
const { hostView, moduleFactory }=await import(`${appRoot}/dist/runtime/generated-module/entry-registry.js`);
function success(result){assert.equal(result.kind,'ok');return result.value;}
function returned(result){assert.equal(result.kind,'completed');return result.value;}

// Original runtime owners with actual55 emission below; no admitted Source image or provider claim.
export function originalModuleFixture(build, options = {}) {
  const live = { bytes: 0n, items: 0n };
  const binding = new OriginalRootBinding(2);
  const type = bufferValueType({ id: 'original-root-bytes', revision: 'v1' }, 'Bytes');
  let module;
  let entries;
  let nativeOwner;
  let notifications = 0;
  const factory = (binder) => build(binder, type, { module, memory: module.memory });
  const native = () => {
    assert.ok(nativeOwner, 'actual provider ledger must be selected before any observation');
    return nativeOwner.observation;
  };
  const root = success(
    CompletionCoordinator.reserve(
      {
        memory: {
          work: {
            funded: 1000000n,
            maxDepth: 16,
            maxScopes: 32,
            liveBytes: 100000n,
            liveItems: 20000n,
          },
          store: { nodes: 128n, edges: 128n, payloadBytes: 4096n, references: 128n },
          buffers: { outputBytes: 4096n, references: 128n },
          rootReservation: { bytes: 512n, items: 256n },
        },
        access: { completion_reads: 2, final_report_reads: 1, views_per_read: 8 },
        maximumAccessSlots: 24,
        fixedCompletionViews: 4,
        fixedFinalViews: 4,
        journal: { operations: 0, cleanup: 0, secondary: 64 },
        argumentTickets: 2,
        control: { frames: 1, operations: ['assert'], entryCost: 1n },
        arguments: binding.arguments,
        validateStart: () => 'ready',
        result: binding.result,
        terminalKind: 'source_result',
        completion: completionPresentation(binding.projection),
        final: finalReportPresentation(),
        consumer: () => {
          ++notifications;
        },
        native: {
          items: () => native().items(),
          bytes: () => native().bytes(),
          incomplete: () => native().incomplete(),
        },
        calls: {
          // This is the actual invoked native fixture factory, not a forged admitted Source image.
          image: factory,
          contexts: options.contexts ?? 8,
          reservation: { bytes: 64n, items: 32n },
          dispatch: {
            queued: options.child ? 2 : 1,
            eventBytes: 0n,
            admissionCost: 0n,
            dispatchCost: 0n,
          },
          frames: Array.from({ length: options.child ? 2 : 1 }, (_value, index) => ({
            callbacks: index === 0 ? (options.entryCallbacks ?? 0) : 0,
            reserve: (context, id, failure) => {
              if (!module) {
                success(context.memory.store.register([type]));
                module = success(
                  returned(
                    OriginalModule.reserve(context.memory, {
                      entries: options.entries ?? (options.child ? 2 : 1),
                      occurrences: 2,
                      contexts: options.contexts ?? 8,
                      cleanupItems: options.cleanupItems ?? 8,
                      argumentTickets: 2,
                      callbackTickets: options.callbackTickets ?? 0,
                      bindingBytes: 1024n,
                    }),
                  ),
                );
                entries = success(returned(module.build(factory)));
                success(module.bindRoot(entries.entry, binding));
                assert.equal(
                  module.bindRoot(entries.entry, new OriginalRootBinding(2)).error,
                  'duplicate_entry',
                );
                nativeOwner = new NativeRetirementOwner(context.memory.stop, 1, failure.contract);
                nativeOwner.seal();
              }
              return success(
                module.frameFactory(index === 0 ? entries.entry : entries.child),
              ).reserve(context, id, failure);
            },
          })),
        },
      },
      {
        admit: (bytes, items) => {
          live.bytes += bytes;
          live.items += items;
          return true;
        },
        released: (bytes, items) => {
          live.bytes -= bytes;
          live.items -= items;
        },
      },
    ),
  );
  assert.equal(module.memory, root.memory);
  assert.equal(moduleFactory(module.identity), factory);
  assert.equal(hostView(entries.entry), undefined);
  assert.equal('prepare' in entries.entry, false);
  const input = () =>
    success(returned(root.memory.buffers.fromHostBytes(new Uint8Array([3, 7, 11]))));
  const start = (value) => {
    const builder = success(root.builder());
    const envelope = success(returned(binding.adopt(root, builder, [value])));
    const run = success(root.start(envelope));
    const context = root.calls.context;
    assert.equal(context.memory, root.memory);
    const args = root.originalArguments(context);
    assert.ok(args);
    assert.equal(root.originalArguments({}), undefined);
    const frame = module.occurrences(entries.entry, context)[0];
    assert.ok(frame);
    assert.equal(frame.begin(args), true);
    assert.equal(frame.begin(args), false);
    return { run, context, args, frame };
  };
  const finish = (kind = 'after_invocation', overall = 'success') => {
    const progress = root.close();
    assert.equal(progress.kind, 'closed');
    assert.equal(module.reconcile().kind, 'complete');
    assert.equal(binding.revoke({}), false);
    assert.equal(binding.revoke(root), true);
    const read = success(root.final.read(progress.report));
    assert.equal(success(read.view.kind()), kind);
    assert.equal(success(read.view.overall()), overall);
    assert.equal(root.final.release(progress.report).error, 'busy');
    success(endReadLease('final_report', read));
    success(root.final.release(progress.report));
    assert.deepEqual(live, { bytes: 0n, items: 0n });
  };
  return {
    root,
    module,
    entries,
    binding,
    input,
    start,
    finish,
    notifications: () => notifications,
  };
}
