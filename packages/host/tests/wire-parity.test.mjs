// Parity with the Rust contract: the fixtures are messages as `lwy-wire` serializes them, so a
// shape the Rust side changes fails here before a native shell and a page disagree.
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
const { HOST_METHODS, HOST_PROTOCOL, createHostClient, createHostServer, hostMethodValues } =
  await loader.load('/src/index.ts');
const { isWire } = await loader.load('/src/wire.ts');
const fixtures = JSON.parse(
  readFileSync(new URL('./fixtures/host-wire.json', import.meta.url), 'utf8'),
);

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

/** A server over a scripted channel: `deliver` feeds it a message, `sent` collects its output. */
function scriptedServer(handlers) {
  const listeners = new Set();
  const sent = [];
  const served = createHostServer(
    {
      send: (message) => sent.push(structuredClone(message)),
      subscribe(listener) {
        listeners.add(listener);
        return () => listeners.delete(listener);
      },
    },
    handlers,
  );
  const deliver = (message) => {
    for (const listener of listeners) listener(structuredClone(message));
  };
  return { served, sent, deliver };
}

/** Handlers that record every dispatch by method name. */
function recordingHandlers(log) {
  const record =
    (method, result) =>
    async (...args) => {
      log.push([method, ...args]);
      return result;
    };
  return {
    presentation: () => {
      log.push(['presentation']);
      return fixtures.presentation;
    },
    call: record('call', fixtures.reply.result),
    storeGet: record('store.get', null),
    storeSet: record('store.set'),
    storeDelete: record('store.delete'),
    notify: record('notify'),
    open: record('open'),
    clipboardWrite: record('clipboard.write'),
    download: record('download', fixtures.downloadReply.result),
  };
}

test('the TypeScript method set equals the Rust contract', () => {
  assert.deepEqual([...hostMethodValues], fixtures.methods);
  assert.deepEqual([...HOST_METHODS], fixtures.methods);
});

test('Rust-emitted requests reach the right handler with the right arguments', async () => {
  const log = [];
  const { sent, deliver } = scriptedServer(recordingHandlers(log));
  deliver(fixtures.callRequest);
  deliver(fixtures.storeSetRequest);
  deliver(fixtures.clipboardRequest);
  deliver(fixtures.downloadRequest);
  await settle();
  assert.ok(log[0][3].signal instanceof AbortSignal);
  assert.deepEqual(log, [
    ['call', ...fixtures.callRequest.args, { signal: log[0][3].signal }],
    ['store.set', ...fixtures.storeSetRequest.args],
    ['clipboard.write', ...fixtures.clipboardRequest.args],
    ['download', ...fixtures.downloadRequest.args],
  ]);
  // The download's reply is the Rust fixture reply.
  const saved = sent.find((message) => message.id === fixtures.downloadRequest.id);
  assert.deepEqual(
    { id: saved.id, ok: saved.ok, result: saved.result },
    {
      id: fixtures.downloadReply.id,
      ok: fixtures.downloadReply.ok,
      result: fixtures.downloadReply.result,
    },
  );
  // The reply to the call request carries what the fixture reply does.
  const reply = sent.find((message) => message.id === fixtures.callRequest.id);
  assert.equal(reply.ok, true);
  assert.deepEqual(reply.result, fixtures.reply.result);
  assert.ok(sent.every(isWire));
});

test('the server dispatches every contract method and nothing else', async () => {
  const log = [];
  const { sent, deliver } = scriptedServer(recordingHandlers(log));
  const args = {
    presentation: [],
    call: ['/api/x', {}],
    'store.get': ['k'],
    'store.set': ['k', 1],
    'store.delete': ['k'],
    notify: ['title', 'body'],
    open: ['https://example.com/'],
    'clipboard.write': [{ mime: 'text/plain', text: 'x' }],
    download: ['x.txt', { mime: 'text/plain', text: 'x' }],
  };
  for (const [index, method] of fixtures.methods.entries())
    deliver({ lwyHost: HOST_PROTOCOL, kind: 'request', id: index + 1, method, args: args[method] });
  await settle();
  assert.deepEqual(new Set(log.map(([method]) => method)), new Set(hostMethodValues));
  assert.ok(sent.every((message) => message.ok === true));
  deliver({ ...fixtures.callRequest, id: 99, method: 'not.a.method' });
  await settle();
  assert.equal(sent.at(-1).error, fixtures.failure.error);
});

test('Rust-emitted replies and events pass isWire and reach the page', async () => {
  for (const message of [fixtures.reply, fixtures.failure, fixtures.event])
    assert.ok(isWire(message), message.kind);
  const listeners = new Set();
  const outbox = [];
  const host = createHostClient({
    send: (message) => outbox.push(message),
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  });
  const deliver = (message) => {
    for (const listener of listeners) listener(structuredClone(message));
  };
  const events = [];
  host.subscribe((event) => events.push(event));
  deliver(fixtures.event);
  assert.deepEqual(events, [fixtures.event.event]);

  // The client numbers its requests from 1; answer each with the fixture reply under its id.
  const pending = [];
  for (let id = 1; id < fixtures.failure.id - 1; id++) pending.push(host.presentation());
  const answered = host.call('/api/x');
  const failed = host.presentation();
  deliver({ ...fixtures.reply, id: fixtures.failure.id - 1 });
  deliver(fixtures.failure);
  assert.deepEqual(await answered, fixtures.reply.result);
  await assert.rejects(failed, new RegExp(fixtures.failure.error));
  assert.ok(outbox.every((message) => message.lwyHost === HOST_PROTOCOL && isWire(message)));
  host.close();
  await Promise.allSettled(pending);
});
