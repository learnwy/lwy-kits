import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { createServer } from 'vite';

const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../', import.meta.url)),
});
after(() => loader.close());
const {
  DaemonRequestError,
  errorCodeForStatus,
  errorCodeStatus,
  errorCodeValues,
  isOptimisticConflictError,
  isTransientOfflineError,
  readDaemonError,
} = await loader.load('/src/index.ts');
const fixtures = JSON.parse(
  readFileSync(new URL('./fixtures/daemon-wire.json', import.meta.url), 'utf8'),
);

test('the Rust-emitted error bodies decode as sent, from text or parsed JSON', () => {
  assert.deepEqual(readDaemonError(409, JSON.stringify(fixtures.errorBody)), {
    ...fixtures.errorBody,
    status: 409,
  });
  assert.deepEqual(readDaemonError(404, fixtures.errorBodyMinimal), {
    ...fixtures.errorBodyMinimal,
    status: 404,
  });
});

test('every code has a status, and each status maps back to its code', () => {
  for (const code of errorCodeValues) assert.equal(errorCodeForStatus(errorCodeStatus[code]), code);
});

test('a status without an error body falls back like ErrorCode::for_status', () => {
  assert.equal(errorCodeForStatus(422), 'bad_request');
  assert.equal(errorCodeForStatus(418), 'bad_request');
  assert.equal(errorCodeForStatus(507), 'internal');
  assert.equal(errorCodeForStatus(200), 'internal');
  assert.deepEqual(readDaemonError(401, ''), {
    code: 'unauthorized',
    message: 'HTTP 401',
    status: 401,
  });
  // A body relayed from a boundary service stays visible as the detail.
  assert.deepEqual(readDaemonError(502, 'upstream refused\n'), {
    code: 'upstream',
    message: 'HTTP 502',
    detail: 'upstream refused',
    status: 502,
  });
});

test('a body with an unknown code or wrong field types is not trusted as an error body', () => {
  const unknown = readDaemonError(409, JSON.stringify({ code: 'teapot', message: 'x' }));
  assert.equal(unknown.code, 'conflict');
  assert.equal(unknown.message, 'HTTP 409');
  const legacy = readDaemonError(409, { check: 'slug', state: 'wrong', detail: 'taken' });
  assert.equal(legacy.code, 'conflict');
  const mistyped = readDaemonError(400, { code: 'bad_request', message: 'm', detail: 3 });
  assert.deepEqual(mistyped, { code: 'bad_request', message: 'm', status: 400 });
});

test('DaemonRequestError carries the error and names it in the message', () => {
  const error = new DaemonRequestError(readDaemonError(404, fixtures.errorBodyMinimal), 'read');
  assert.ok(error instanceof Error);
  assert.equal(error.daemon.code, 'not_found');
  assert.equal(error.message, 'read: unknown extension (not_found, HTTP 404)');
});

test('rate_limited maps to 429 and conflict/offline classifiers recognize daemon failures', () => {
  assert.equal(errorCodeForStatus(429), 'rate_limited');
  assert.equal(errorCodeStatus.rate_limited, 429);
  assert.equal(
    isOptimisticConflictError({ daemon: { code: 'conflict', check: 'if-match' } }),
    true,
  );
  assert.equal(isOptimisticConflictError({ name: 'RecordConflictError' }), true);
  assert.equal(isOptimisticConflictError({ daemon: { code: 'conflict', check: 'slug' } }), false);
  assert.equal(
    isTransientOfflineError({ daemon: { check: 'network', code: 'unavailable' } }),
    true,
  );
  assert.equal(isTransientOfflineError({ daemon: { code: 'bad_request' } }), false);
});
