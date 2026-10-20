import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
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
    async clipboardWrite(content) {
      log.push(['clipboard', content]);
    },
    async download(name, content) {
      log.push(['download', name, content]);
      return name.startsWith('cancel') ? 'cancelled' : 'saved';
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
  await host.clipboard.write({ mime: 'text/plain', text: 'hi' });
  assert.equal(
    await host.download('qr.png', { mime: 'image/png', base64: 'iVBORw0KGgo=' }),
    'saved',
  );
  assert.equal(await host.download('cancel.txt', { mime: 'text/plain', text: '' }), 'cancelled');
  assert.deepEqual(log, [
    ['call', '/api/canteen/menu', { method: 'GET' }],
    ['get', 'prefs'],
    ['get', 'missing'],
    ['set', 'prefs', { a: 1 }],
    ['delete', 'prefs'],
    ['notify', 'Hello', 'world'],
    ['open', 'https://example.com/'],
    ['clipboard', { mime: 'text/plain', text: 'hi' }],
    ['download', 'qr.png', { mime: 'image/png', base64: 'iVBORw0KGgo=' }],
    ['download', 'cancel.txt', { mime: 'text/plain', text: '' }],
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
    [
      'presentation',
      'call',
      'store.get',
      'store.set',
      'store.delete',
      'notify',
      'open',
      'clipboard.write',
      'download',
    ],
  );
});

test('clipboard and download content is checked before any handler runs', async () => {
  const { client, server } = pair();
  const log = [];
  const host = createHostClient(client);
  createHostServer(server, handlers(log));
  await assert.rejects(host.clipboard.write({ text: 'x' }), /mime must be a media type/);
  await assert.rejects(
    host.clipboard.write({ mime: 'text/plain', text: 'x', base64: 'eA==' }),
    /exactly one of text or base64/,
  );
  await assert.rejects(host.clipboard.write({ mime: 'text/plain' }), /exactly one/);
  await assert.rejects(
    host.download('../etc/passwd', { mime: 'text/plain', text: 'x' }),
    /plain file name/,
  );
  await assert.rejects(host.download('', { mime: 'text/plain', text: 'x' }), /plain file name/);
  const huge = 'x'.repeat(16 * 1024 * 1024 + 1);
  await assert.rejects(host.download('big.txt', { mime: 'text/plain', text: huge }), /too large/);
  assert.deepEqual(log, []);
});

test('blobs become host content: text types as text, others as base64', async () => {
  const { hostContentFromBlob, bytesFromBase64, hostContentSize } =
    await loader.load('/src/content.ts');
  const text = await hostContentFromBlob(new Blob(['{"a":1}'], { type: 'application/json' }));
  assert.deepEqual(text, { mime: 'application/json', text: '{"a":1}' });
  const bytes = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0, 255]);
  const image = await hostContentFromBlob(new Blob([bytes], { type: 'image/png' }));
  assert.equal(image.mime, 'image/png');
  assert.deepEqual([...bytesFromBase64(image.base64)], [...bytes]);
  assert.equal(hostContentSize(image), bytes.length);
});

test('a silent host times out the call instead of hanging the page', async () => {
  const { client } = pair();
  const host = createHostClient(client, { timeoutMs: 20 });
  await assert.rejects(host.presentation(), /did not answer presentation within 20ms/);
});
