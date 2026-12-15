import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// CAS (optimistic concurrency) for the records client: GET exposes the strong ETag, a write can
// forward `If-Match`, and the daemon's `check: 'if-match'` 409 becomes a typed
// `RecordConflictError` that the IO never retries or reconciles. The synthetic daemon is in
// process; nothing touches a real data plane.
const dom = new JSDOM('<!doctype html><body></body>', { url: 'http://localhost/page' });
for (const name of ['window', 'document', 'navigator', 'HTMLElement', 'Node', 'localStorage']) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}

/** Every request as the IO sees it, including the headers the caller forwarded. */
const requests = [];
const routes = new Map();
globalThis.fetch = async (url, init = {}) => {
  const method = init.method ?? 'GET';
  const headers = new Headers(init.headers);
  requests.push({
    method,
    url,
    body: init.body,
    ifMatch: headers.get('if-match'),
  });
  const answer = routes.get(`${method} ${url}`);
  if (answer instanceof Error) throw answer;
  if (typeof answer === 'function') return answer(init);
  return Response.json({ code: 'not_found', message: 'no such record' }, { status: 404 });
};
const reset = () => {
  requests.length = 0;
  routes.clear();
};
const done = () => new Response(null, { status: 204, headers: { ETag: '"new-etag"' } });
const conflict = (check) =>
  Response.json(
    check
      ? { code: 'conflict', message: 'changed', check }
      : { code: 'conflict', message: 'plane' },
    { status: 409 },
  );
const networkDown = new TypeError('network down');

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const records = await loader.load('/src/hooks/use-records/index.ts');
const {
  isRecordConflictError,
  readRecordWithEtag,
  updateRecord,
  writeRecord,
  RecordConflictError,
} = records;

const api = (path, init) => fetch(path, init);
const signal = () => new AbortController().signal;
const PATH = '/api/records/self/focus-sessions/2026-12-15';
const ETAG = '"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"';

test('readRecordWithEtag returns the body and the quoted strong ETag verbatim', async () => {
  reset();
  routes.set(`GET ${PATH}`, () =>
    Response.json({ version: 1, sessions: [] }, { headers: { ETag: ETAG } }),
  );
  const result = await readRecordWithEtag(api, PATH, signal());
  assert.deepEqual(result, { value: { version: 1, sessions: [] }, etag: ETAG });
  assert.equal(requests[0].method, 'GET');
});

test('readRecordWithEtag maps a missing record to null value and null etag', async () => {
  reset();
  routes.set(`GET ${PATH}`, () =>
    Response.json({ code: 'not_found', message: 'no such record' }, { status: 404 }),
  );
  const result = await readRecordWithEtag(api, PATH, signal());
  assert.deepEqual(result, { value: null, etag: null });
});

test('writeRecord forwards If-Match exactly and is done on 204 with one request', async () => {
  reset();
  routes.set(`PUT ${PATH}`, done);
  await writeRecord(api, PATH, { version: 1 }, signal(), { ifMatch: ETAG });
  assert.equal(requests.length, 1);
  assert.equal(requests[0].method, 'PUT');
  assert.equal(requests[0].ifMatch, ETAG);
});

test('writeRecord without a precondition sends no If-Match and keeps unconditional behavior', async () => {
  reset();
  routes.set(`PUT ${PATH}`, done);
  await writeRecord(api, PATH, { version: 1 }, signal());
  assert.equal(requests.length, 1);
  assert.equal(requests[0].ifMatch, null);
});

test('a 409 check:if-match becomes RecordConflictError carrying the stale ETag and does not retry', async () => {
  reset();
  routes.set(`PUT ${PATH}`, () => conflict('if-match'));
  routes.set(`GET ${PATH}`, () => Response.json({ version: 1 }, { headers: { ETag: ETAG } }));
  await assert.rejects(
    writeRecord(api, PATH, { version: 1 }, signal(), { ifMatch: ETAG }),
    (error) => {
      assert.ok(isRecordConflictError(error), 'the error is the typed conflict');
      assert.ok(error instanceof RecordConflictError);
      assert.equal(error.code, 'conflict');
      assert.equal(error.name, 'RecordConflictError');
      assert.equal(error.expectedEtag, ETAG);
      assert.equal(error.daemon.code, 'conflict');
      assert.equal(error.daemon.check, 'if-match');
      // It stays a DaemonRequestError for callers that branch on `.daemon`.
      assert.equal(error.daemon.status, 409);
      return true;
    },
  );
  assert.deepEqual(
    requests.map((r) => r.method),
    ['PUT'],
    'the IO neither reads back nor retries a CAS conflict',
  );
});

test('a generic 409 (no if-match check) stays a daemon failure, not a RecordConflictError', async () => {
  reset();
  routes.set(`PUT ${PATH}`, () => conflict(undefined));
  await assert.rejects(
    writeRecord(api, PATH, { version: 1 }, signal(), { ifMatch: ETAG }),
    (error) => {
      assert.equal(isRecordConflictError(error), false);
      assert.equal(error.daemon.code, 'conflict');
      return true;
    },
  );
  assert.deepEqual(
    requests.map((r) => r.method),
    ['PUT'],
  );
});

test('a network failure with a precondition is thrown without read-back reconciliation', async () => {
  reset();
  routes.set(`PUT ${PATH}`, networkDown);
  routes.set(`GET ${PATH}`, () => Response.json({ version: 1 }));
  await assert.rejects(
    writeRecord(api, PATH, { version: 1 }, signal(), { ifMatch: ETAG }),
    (error) => error.daemon?.check === 'network',
  );
  assert.deepEqual(
    requests.map((r) => r.method),
    ['PUT'],
    'a CAS write owns its own re-read/merge; the blind reconcile must not run',
  );
});

test('a network failure without a precondition keeps the read-back reconciliation', async () => {
  reset();
  routes.set(`PUT ${PATH}`, networkDown);
  routes.set(`GET ${PATH}`, () => Response.json({ version: 1 }));
  // The read-back JSON equals the document, so the write is considered done.
  await writeRecord(api, PATH, { version: 1 }, signal());
  assert.deepEqual(
    requests.map((r) => r.method),
    ['PUT', 'GET'],
  );
});

test('updateRecord forwards the precondition to the write', async () => {
  reset();
  routes.set(`GET ${PATH}`, () =>
    Response.json({ version: 1, sessions: [] }, { headers: { ETag: ETAG } }),
  );
  routes.set(`PUT ${PATH}`, done);
  const parse = (doc) =>
    doc && typeof doc === 'object' && Array.isArray(doc.sessions)
      ? { ok: true, value: doc }
      : { ok: false, error: 'bad' };
  const result = await updateRecord(
    api,
    PATH,
    parse,
    (current) => ({
      document: { ...current, sessions: [...current.sessions, { id: 'e1' }] },
      result: 'ok',
    }),
    signal(),
    { ifMatch: ETAG },
  );
  assert.equal(result, 'ok');
  assert.equal(requests.at(-1).method, 'PUT');
  assert.equal(requests.at(-1).ifMatch, ETAG);
});
