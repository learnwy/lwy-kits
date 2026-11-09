// H metadata and actual Rust-emitted package; this does not qualify Source G.
import { Work, Store } from '@learnwy/app-core/values';
import { Buffers } from '@learnwy/app-core/std';
import { bindGeneratedHostModuleV1 } from '@learnwy/app-core/runtime';
import type { GeneratedBindingLimitsV1 } from '@learnwy/app-core/runtime';
import { createLwyTypes, generated } from 'synthetic';
const { createModule, createSecondModule } = generated;
import type { LwyTypeOwners } from 'synthetic';

const opened = Work.open(
  { funded: 1_000_000n, maxScopes: 16, maxDepth: 64, liveBytes: 1_000_000n, liveItems: 100_000n },
  { cancelled: () => false, admit: () => true, released: () => undefined },
);
if (opened.kind === 'err') throw new Error('Work did not open');
const work = opened.value;
const store = new Store(work, { nodes: 1000n, edges: 1000n, payloadBytes: 100_000n, references: 1000n });
const buffers = new Buffers(work, { outputBytes: 100_000n, references: 1000n });
const limits: GeneratedBindingLimitsV1 = {
  entries: 2, frames: 2, contexts: 4, callbackTickets: 2, cleanupItems: 4,
  argumentOffers: 2, bindingBytes: 65_536n,
  completionAccess: { completion_reads: 2, final_report_reads: 2, views_per_read: 2 },
};
let retained: LwyTypeOwners | undefined;
const bound = bindGeneratedHostModuleV1({ work, store, buffers }, limits, (binder) => {
  const owners = createLwyTypes(binder, { types: {}, optionalFields: {}, optionalCases: {}, tupleNames: {} });
  if (owners.kind === 'err') return owners;
  retained = owners.value;
  const first = createModule(binder, { owners: owners.value, definitions: () => ({}), helpers: () => ({}) });
  if (first.kind === 'err') return first;
  return createSecondModule(binder, { owners: owners.value, definitions: () => ({}), helpers: () => ({}) });
});
if (bound.kind !== 'completed' || bound.value.kind !== 'err' || bound.value.error !== 'missing_binding') {
  throw new Error('An empty factory acquired a callable host module');
}

// Run after the nonempty Boolean positive. An old binder table is never a new owner.
const foreign = bindGeneratedHostModuleV1({ work, store, buffers }, limits, (binder) => {
  if (!retained) throw new Error('Missing positive owner table');
  return createModule(binder, { owners: retained, definitions: () => ({}), helpers: () => ({}) });
});
if (foreign.kind !== 'completed' || foreign.value.kind !== 'err' || foreign.value.error !== 'invalid_owners') {
  throw new Error('A second binder accepted the first binder owner table');
}
if (buffers.close().kind !== 'ok') throw new Error('Buffers did not close');
if (store.close().kind !== 'ok') throw new Error('Store did not close');
const closed = work.close();
if (closed.kind !== 'ok' || closed.value.liveBytes !== 0n || closed.value.liveItems !== 0n) {
  throw new Error('Generated module left live ownership');
}
