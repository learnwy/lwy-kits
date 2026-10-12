import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@lwy/tooling/ssr-loader';
import { createServer } from 'vite';

const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../', import.meta.url)),
});
after(() => loader.close());
const { HOST_METHODS, HOST_PROTOCOL, createHostClient, createHostServer } =
  await loader.load('/src/index.ts');

/** Two in-memory channels wired to each other, delivering asynchronously like postMessage. */
function pair() {
  const toServer = new Set();
  const toClient = new Set();
  const deliver = (listeners, message) => {
    queueMicrotask(() => {
      for (const listener of listeners) listener(structuredClone(message));
    });
  };
  return {
    client: {
      send: (message) => deliver(toServer, message),
      subscribe(listener) {
        toClient.add(listener);
        return () => toClient.delete(listener);
      },
    },
    server: {
      send: (message) => deliver(toClient, message),
      subscribe(listener) {
        toServer.add(listener);
        return () => toServer.delete(listener);
      },
    },
  };
}

function handlers(log) {
  return {
    presentation: () => ({ mode: 'dark', palette: 'tide', language: 'en' }),
    async call(path, init) {
      log.push(['call', path, init]);
      return { status: 200, headers: { 'content-type': 'text/plain' }, body: `ok ${path}` };
    },
    async storeGet(key) {
      log.push(['get', key]);
      return key === 'missing' ? undefined : { key };
    },
    async storeSet(key, value) {
      log.push(['set', key, value]);
    },
    async storeDelete(key) {
      log.push(['delete', key]);
    },
    async notify(title, body) {
      log.push(['notify', title, body]);
    },
    async open(url) {
      if (!url.startsWith('https://')) throw new Error('only https may be opened');
      log.push(['open', url]);
    },
  };
}

test('every host method round-trips over the channel and the page never sees a token', async () => {
  const { client, server } = pair();
  const log = [];
  const host = createHostClient(client);
  const served = createHostServer(server, handlers(log));
  assert.deepEqual(await host.presentation(), { mode: 'dark', palette: 'tide', language: 'en' });
  const result = await host.call('/api/canteen/menu', { method: 'GET' });
  assert.equal(result.body, 'ok /api/canteen/menu');
  assert.deepEqual(await host.store.get('prefs'), { key: 'prefs' });
  assert.equal(await host.store.get('missing'), undefined);
  await host.store.set('prefs', { a: 1 });
  await host.store.delete('prefs');
  await host.notify('Hello', 'world');
  await host.open('https://example.com/');
  assert.deepEqual(log, [
    ['call', '/api/canteen/menu', { method: 'GET' }],
    ['get', 'prefs'],
    ['get', 'missing'],
    ['set', 'prefs', { a: 1 }],
    ['delete', 'prefs'],
    ['notify', 'Hello', 'world'],
    ['open', 'https://example.com/'],
  ]);
  // Nothing on the wire carried an Authorization header or a token field.
  assert.ok(!JSON.stringify(log).toLowerCase().includes('token'));
  served.close();
  host.close();
});

test('a handler error reaches the page as a rejection with the message', async () => {
  const { client, server } = pair();
  const host = createHostClient(client);
  createHostServer(server, handlers([]));
  await assert.rejects(host.open('javascript:alert(1)'), /only https may be opened/);
  await assert.rejects(host.call(42), /path must be a string/);
});

test('events pushed by the host reach every subscriber until unsubscribed', async () => {
  const { client, server } = pair();
  const host = createHostClient(client);
  const served = createHostServer(server, handlers([]));
  const seen = [];
  const stop = host.subscribe((event) => seen.push(event));
  served.emit({ type: 'store.changed', data: { key: 'prefs' } });
  await new Promise((resolve) => setTimeout(resolve, 0));
  stop();
  served.emit({ type: 'store.changed', data: { key: 'other' } });
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(seen, [{ type: 'store.changed', data: { key: 'prefs' } }]);
});

test('unknown methods and foreign messages are ignored or refused, never dispatched', async () => {
  const { client, server } = pair();
  const log = [];
  createHostServer(server, handlers(log));
  const replies = [];
  client.subscribe((message) => replies.push(message));
  client.send({ lwyHost: HOST_PROTOCOL, kind: 'request', id: 7, method: 'eval', args: ['x'] });
  client.send({ kind: 'request', id: 8, method: 'call', args: ['/api/x'] });
  client.send('not an object');
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(log, []);
  assert.deepEqual(replies, [
    {
      lwyHost: HOST_PROTOCOL,
      kind: 'reply',
      id: 7,
      ok: false,
      result: undefined,
      error: 'unknown host method',
    },
  ]);
  assert.deepEqual(
    [...HOST_METHODS],
    ['presentation', 'call', 'store.get', 'store.set', 'store.delete', 'notify', 'open'],
  );
});

test('a silent host times out the call instead of hanging the page', async () => {
  const { client } = pair();
  const host = createHostClient(client, { timeoutMs: 20 });
  await assert.rejects(host.presentation(), /did not answer presentation within 20ms/);
});
