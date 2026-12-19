import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';
import { packagePath, siblingPackagePath } from '#tests/support/package-root.mjs';

// The records client against a synthetic daemon (never a real data plane): paths and problems,
// the write rule (a 204 is done; only a write with no answer is reconciled by reading back; a
// refusal is final), the read-modify-write that never overwrites an unreadable record, and the
// collection and record hooks. The listing answers are lwy-wire's own fixtures.
const dom = new JSDOM('<!doctype html><body></body>', { url: 'http://localhost/page' });
for (const name of ['window', 'document', 'navigator', 'HTMLElement', 'Node', 'localStorage']) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const wire = JSON.parse(
  readFileSync(
    siblingPackagePath('host', 'tests/fixtures/records-wire.json', import.meta.url),
    'utf8',
  ),
);

/** The synthetic daemon: each `METHOD path` answers from `routes`; every request is logged. */
const requests = [];
const routes = new Map();
globalThis.fetch = async (url, init = {}) => {
  const method = init.method ?? 'GET';
  requests.push({ method, url, body: init.body });
  const answer = routes.get(`${method} ${url}`);
  if (answer instanceof Error) throw answer;
  if (typeof answer === 'function') return answer(init);
  return Response.json({ code: 'not_found', message: 'no such record' }, { status: 404 });
};
const reset = () => {
  requests.length = 0;
  routes.clear();
};
const refusal = (status, code) => () => Response.json({ code, message: code }, { status });
const noAnswer = new TypeError('network down');
const done = () => new Response(null, { status: 204 });

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const records = await loader.load('/src/hooks/use-records/index.ts');
const {
  canRetry,
  readRecord,
  recordsPath,
  recordsProblem,
  updateRecord,
  useRecord,
  useRecordCollection,
  useRecordUpdate,
  useRecordWrite,
  writeRecord,
} = records;

const api = (path, init) => fetch(path, init);
const signal = () => new AbortController().signal;
const failureOf = (promise) =>
  promise.then(
    () => null,
    (error) => error.daemon?.code ?? error.message,
  );

/** A document is a note when it has a string `title`. */
const parseNote = (document) =>
  typeof document?.title === 'string'
    ? { ok: true, value: document.title }
    : { ok: false, error: 'not a note' };

async function mount(element) {
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(element));
  return {
    rerender: (next) => act(async () => root.render(next)),
    unmount: () => act(async () => root.unmount()),
  };
}
const settle = () => act(async () => new Promise((resolve) => setTimeout(resolve, 0)));

test('paths name the boundary and collection the page gives, and refuse names the route would', () => {
  const people = { boundary: 'self', collection: 'people' };
  assert.equal(recordsPath(people), '/api/records/self/people');
  assert.equal(recordsPath(people, 'p-abc123'), '/api/records/self/people/p-abc123');
  assert.equal(
    recordsPath({ boundary: 'self', collection: 'test-results' }, 'p-abc'),
    '/api/records/self/test-results/p-abc',
  );
  for (const bad of ['', '.hidden', 'a/b', 'a b', '..', 'ä', 'a'.repeat(65)]) {
    assert.throws(() => recordsPath(people, bad), RangeError, bad);
    assert.throws(() => recordsPath({ boundary: 'self', collection: bad }), RangeError, bad);
  }
  assert.throws(() => recordsPath({ boundary: '../work', collection: 'people' }), RangeError);
});

test('route failures read as a page states them; Retry only where it can help', () => {
  assert.equal(recordsProblem({ code: 'unavailable', check: 'network' }), 'offline');
  assert.equal(recordsProblem({ code: 'conflict' }), 'no-data-plane');
  assert.equal(recordsProblem({ code: 'forbidden' }), 'forbidden');
  assert.equal(recordsProblem({ code: 'payload_too_large' }), 'too-large');
  assert.equal(recordsProblem({ code: 'unauthorized' }), 'other');
  assert.equal(recordsProblem({ code: 'internal', check: 'response-format' }), 'other');
  assert.equal(canRetry('standalone'), false);
  assert.equal(canRetry('too-large'), false);
  for (const problem of ['offline', 'no-data-plane', 'forbidden', 'unreadable', 'other']) {
    assert.equal(canRetry(problem), true, problem);
  }
});

const NOTE = '/api/records/self/notes/n-1';

test('a write answered 204 is done, with one request and no read-back', async () => {
  reset();
  routes.set(`PUT ${NOTE}`, done);
  await writeRecord(api, NOTE, { title: 'a' }, signal());
  routes.set(`DELETE ${NOTE}`, done);
  await writeRecord(api, NOTE, null, signal());
  assert.deepEqual(
    requests.map((r) => [r.method, r.body]),
    [
      ['PUT', '{"title":"a"}'],
      ['DELETE', undefined],
    ],
  );
});

test('a write with no answer is read back: the same document, or no record for a delete, is done', async () => {
  reset();
  routes.set(`PUT ${NOTE}`, noAnswer);
  routes.set(`GET ${NOTE}`, () => Response.json({ title: 'a' }));
  await writeRecord(api, NOTE, { title: 'a' }, signal());
  assert.deepEqual(
    requests.map((r) => r.method),
    ['PUT', 'GET'],
  );

  routes.set(`GET ${NOTE}`, () => Response.json({ title: 'older' }));
  assert.equal(await failureOf(writeRecord(api, NOTE, { title: 'a' }, signal())), 'unavailable');
  routes.delete(`GET ${NOTE}`);
  assert.equal(
    await failureOf(writeRecord(api, NOTE, { title: 'a' }, signal())),
    'unavailable',
    'a write whose record is absent did not happen',
  );
  routes.set(`GET ${NOTE}`, noAnswer);
  assert.equal(
    await failureOf(writeRecord(api, NOTE, { title: 'a' }, signal())),
    'unavailable',
    'a read-back with no answer settles nothing',
  );

  reset();
  routes.set(`DELETE ${NOTE}`, noAnswer);
  await writeRecord(api, NOTE, null, signal());
  routes.set(`GET ${NOTE}`, () => Response.json({ title: 'a' }));
  assert.equal(await failureOf(writeRecord(api, NOTE, null, signal())), 'unavailable');
});

test('a refused write is final: 403, 409, and 413 reject with their code and read nothing back', async () => {
  for (const [status, code] of [
    [403, 'forbidden'],
    [409, 'conflict'],
    [413, 'payload_too_large'],
  ]) {
    reset();
    routes.set(`PUT ${NOTE}`, refusal(status, code));
    routes.set(`GET ${NOTE}`, () => Response.json({ title: 'a' }));
    assert.equal(await failureOf(writeRecord(api, NOTE, { title: 'a' }, signal())), code);
    assert.deepEqual(
      requests.map((r) => r.method),
      ['PUT'],
      code,
    );
  }
  reset();
  const controller = new AbortController();
  routes.set(`PUT ${NOTE}`, () => {
    controller.abort();
    throw noAnswer;
  });
  routes.set(`GET ${NOTE}`, () => Response.json({ title: 'a' }));
  await assert.rejects(writeRecord(api, NOTE, { title: 'a' }, controller.signal));
  assert.deepEqual(
    requests.map((r) => r.method),
    ['PUT'],
    'an aborted write is not reconciled',
  );
});

test('an update reads fresh, never overwrites an unreadable record, and starts one that is absent', async () => {
  reset();
  routes.set(`GET ${NOTE}`, () => Response.json({ version: 2 }));
  routes.set(`PUT ${NOTE}`, done);
  const append = (current) => ({ document: { title: `${current ?? ''}+` }, result: 'appended' });
  assert.match(
    await failureOf(updateRecord(api, NOTE, parseNote, append, signal())),
    /cannot be read: not a note/,
  );
  assert.deepEqual(
    requests.map((r) => r.method),
    ['GET'],
    'nothing is written over a record the page cannot read',
  );

  reset();
  routes.set(`PUT ${NOTE}`, done);
  assert.equal(await updateRecord(api, NOTE, parseNote, append, signal()), 'appended');
  assert.deepEqual(
    requests.map((r) => [r.method, r.body]),
    [
      ['GET', undefined],
      ['PUT', '{"title":"+"}'],
    ],
  );

  reset();
  routes.set(`GET ${NOTE}`, () => Response.json({ title: 'a' }));
  routes.set(`PUT ${NOTE}`, done);
  await updateRecord(api, NOTE, parseNote, append, signal());
  assert.equal(requests.at(-1).body, '{"title":"a+"}');
  assert.equal(await readRecord(api, '/api/records/self/notes/absent', signal()), null);
});

test('a collection reads the listing, then each record; a refetch reads only what changed', async () => {
  reset();
  const listing = '/api/records/self/notes';
  routes.set(`GET ${listing}`, () => Response.json(wire.listing));
  routes.set(`GET ${listing}/a-1`, () => Response.json({ title: 'first' }));
  routes.set(`GET ${listing}/b.2`, () => Response.json({ other: true }));
  let seen;
  let write;
  function Probe({ scope }) {
    seen = useRecordCollection(scope, parseNote);
    write = useRecordWrite({ boundary: 'self', collection: 'notes' });
    return null;
  }
  const view = await mount(
    createElement(Probe, { scope: { boundary: 'self', collection: 'notes' } }),
  );
  await settle();
  assert.equal(seen.status, 'ready');
  assert.deepEqual(
    seen.entries.map((e) => [e.key, e.modified, e.value, e.problem]),
    [
      ['a-1', 1790000000000, 'first', null],
      ['b.2', null, null, 'not a note'],
    ],
  );
  assert.equal(seen.problem, null);

  // A write invalidates the listing; only the record whose time changed is read again.
  const changed = structuredClone(wire.listing);
  changed.entries[0].modified_ms += 1;
  routes.set(`GET ${listing}`, () => Response.json(changed));
  routes.set(`PUT ${listing}/a-1`, done);
  routes.set(`GET ${listing}/a-1`, () => Response.json({ title: 'second' }));
  requests.length = 0;
  await act(async () => {
    await write.run({ key: 'a-1', document: { title: 'second' } });
  });
  await settle();
  assert.deepEqual(
    requests.map((r) => `${r.method} ${r.url}`),
    [`PUT ${listing}/a-1`, `GET ${listing}`, `GET ${listing}/a-1`],
  );
  assert.equal(seen.entries[0].value, 'second');

  // A later failure keeps the entries and says why they may be out of date.
  routes.set(`GET ${listing}`, noAnswer);
  await act(async () => seen.refetch());
  await settle();
  assert.equal(seen.status, 'ready');
  assert.equal(seen.problem, 'offline');
  assert.equal(seen.entries.length, 2);

  await view.rerender(createElement(Probe, { scope: null }));
  assert.equal(seen.status, 'standalone');
  assert.equal(seen.problem, 'standalone');
  assert.deepEqual(seen.entries, []);
  await view.unmount();
});

test('a collection that cannot be read says why, with the kit sentence only for other', async () => {
  for (const [answer, problem, worded] of [
    [refusal(409, 'conflict'), 'no-data-plane', false],
    [refusal(403, 'forbidden'), 'forbidden', false],
    [noAnswer, 'offline', false],
    [refusal(500, 'internal'), 'other', true],
  ]) {
    reset();
    const collection = `c-${problem}`;
    routes.set(`GET /api/records/self/${collection}`, answer);
    let seen;
    function Probe() {
      seen = useRecordCollection({ boundary: 'self', collection }, parseNote);
      return null;
    }
    const view = await mount(createElement(Probe));
    await settle();
    assert.equal(seen.status, 'failed', problem);
    assert.equal(seen.problem, problem);
    assert.equal(seen.message !== null, worded, problem);
    await view.unmount();
  }
});

test('one record: absent is ready and empty, unreadable fails as unreadable, a refusal names it', async () => {
  reset();
  const scope = { boundary: 'self', collection: 'one' };
  routes.set('GET /api/records/self/one/kept', () => Response.json({ title: 'kept' }));
  routes.set('GET /api/records/self/one/odd', () => Response.json({ version: 2 }));
  routes.set('GET /api/records/self/one/hidden', refusal(403, 'forbidden'));
  let seen;
  let update;
  function Probe({ recordKey }) {
    seen = useRecord(recordKey === undefined ? null : scope, recordKey ?? null, parseNote);
    update = useRecordUpdate(scope, parseNote);
    return null;
  }
  const view = await mount(createElement(Probe, {}));
  assert.equal(seen.status, 'none');
  for (const [key, status, value, problem] of [
    ['kept', 'ready', 'kept', null],
    ['absent', 'ready', null, null],
    ['odd', 'failed', null, 'unreadable'],
    ['hidden', 'failed', null, 'forbidden'],
  ]) {
    await view.rerender(createElement(Probe, { recordKey: key }));
    await settle();
    assert.deepEqual([seen.status, seen.value, seen.problem], [status, value, problem], key);
  }
  assert.equal(seen.message, null);

  // An update of the absent record writes it, and the record reads again.
  let stored = null;
  routes.set('PUT /api/records/self/one/absent', (init) => {
    stored = JSON.parse(init.body);
    return done();
  });
  routes.set('GET /api/records/self/one/absent', () =>
    stored === null
      ? Response.json({ code: 'not_found', message: 'none' }, { status: 404 })
      : Response.json(stored),
  );
  await view.rerender(createElement(Probe, { recordKey: 'absent' }));
  await settle();
  let outcome;
  await act(async () => {
    outcome = await update.run({
      key: 'absent',
      change: (current) => ({ document: { title: 'new' }, result: current }),
    });
  });
  await settle();
  assert.deepEqual(outcome, { status: 'ok', result: null });
  assert.deepEqual([seen.status, seen.value], ['ready', 'new']);
  await view.unmount();
});
