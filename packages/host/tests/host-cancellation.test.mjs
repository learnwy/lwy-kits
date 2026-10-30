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
const kit = await loader.load('/src/index.ts');

function pair() {
  const a = new Set();
  const b = new Set();
  const side = (incoming, outgoing) => ({
    subscribe(listener) {
      incoming.add(listener);
      return () => incoming.delete(listener);
    },
    send(message) {
      queueMicrotask(() => {
        for (const listener of outgoing) listener(structuredClone(message));
      });
    },
  });
  return [side(a, b), side(b, a)];
}

test('a pre-aborted hosted call never starts the host handler', async () => {
  const [page, shell] = pair();
  let started = false;
  const server = kit.createHostServer(shell, {
    call: async () => {
      started = true;
      return { status: 200, headers: {}, body: '' };
    },
  });
  const client = kit.createHostClient(page, { callKey: (id) => `synthetic:${id}` });
  try {
    await assert.rejects(client.call('/api/fixture', {}, { signal: AbortSignal.abort() }), {
      name: 'AbortError',
    });
    assert.equal(started, false);
  } finally {
    client.close();
    server.close();
  }
});

const deferred = () => {
  let resolve;
  const promise = new Promise((r) => {
    resolve = r;
  });
  return { promise, resolve };
};
const result = { status: 200, headers: {}, body: 'synthetic' };

test('abort reaches the host signal, ignores late replies, and leaves another call usable', async () => {
  const [page, shell] = pair();
  const entered = deferred();
  const stopped = deferred();
  const release = deferred();
  const server = kit.createHostServer(shell, {
    call: async (path, _init, context) => {
      if (path === '/api/old') {
        context.signal.addEventListener('abort', () => stopped.resolve(), { once: true });
        entered.resolve();
        await release.promise;
      }
      return result;
    },
  });
  const client = kit.createHostClient(page, { callKey: (id) => `fixture:${id}` });
  const controller = new AbortController();
  const old = client.call('/api/old', {}, { signal: controller.signal });
  const rejected = assert.rejects(old, { name: 'AbortError' });
  await entered.promise;
  controller.abort();
  await rejected;
  await stopped.promise;
  assert.deepEqual(await client.call('/api/new'), result);
  release.resolve();
  client.close();
  server.close();
});

test('navigation across generations cannot refill capacity held by noncooperative old calls', () => {
  const owner = kit.createHostCallOwner({ capacity: 1 });
  const first = owner.open();
  const held = first.begin(1, 'old:1');
  first.close();
  for (const key of ['next:1', 'again:1', 'third:1']) {
    const next = owner.open();
    assert.throws(() => next.begin(1, key), /capacity/);
    assert.equal(held.eligible(), false);
    next.close();
  }
  held.finish();
  const next = owner.open();
  const admitted = next.begin(1, 'live:1');
  assert.equal(admitted.eligible(), true);
  admitted.finish();
  owner.close();
});

test('final owner close retains unresolved charges and never reopens admission', async () => {
  const owner = kit.createHostCallOwner({ capacity: 1 });
  const first = owner.open();
  const call = first.begin(1, 'one');
  owner.close();
  assert.equal(call.signal.aborted, true);
  assert.equal(call.eligible(), false);
  assert.throws(() => owner.open().begin(2, 'two'), /closed/);
  call.finish();
  call.finish();
  assert.throws(() => owner.open().begin(3, 'three'), /closed/);
});

test('wrong keys cannot cancel a call and client close is terminal', async () => {
  const owner = kit.createHostCallOwner();
  const generation = owner.open();
  const call = generation.begin(1, 'right');
  generation.cancel(1, 'wrong');
  assert.equal(call.signal.aborted, false);
  generation.cancel(1, 'right');
  assert.equal(call.signal.aborted, true);
  assert.equal(call.eligible(), false);
  call.finish();
  owner.close();
  const [page] = pair();
  const client = kit.createHostClient(page);
  client.close();
  await assert.rejects(client.call('/api/x'), /closed/);
});

test('timeout cancels the remote call and send failure releases the client request', async () => {
  const [page, shell] = pair();
  const stopped = deferred();
  const server = kit.createHostServer(shell, {
    call: async (_path, _init, context) => {
      await new Promise((resolve) =>
        context.signal.addEventListener(
          'abort',
          () => {
            stopped.resolve();
            resolve();
          },
          { once: true },
        ),
      );
      return result;
    },
  });
  const client = kit.createHostClient(page, { timeoutMs: 10, callKey: (id) => `timeout:${id}` });
  await assert.rejects(client.call('/api/held'), /did not answer/);
  await stopped.promise;
  client.close();
  server.close();
  const broken = kit.createHostClient({
    subscribe: () => () => {},
    send: () => {
      throw new Error('synthetic');
    },
  });
  await assert.rejects(broken.call('/api/held'), /channel unavailable/);
  broken.close();
});

test('host deadline requests cancellation without returning a noncooperative execution slot', async () => {
  const owner = kit.createHostCallOwner({ capacity: 1, timeoutMs: 1 });
  const generation = owner.open();
  const call = generation.begin(1, 'held');
  await new Promise((resolve) => call.signal.addEventListener('abort', resolve, { once: true }));
  assert.throws(() => generation.begin(2, 'next'), /capacity/);
  call.finish();
  const next = generation.begin(2, 'next');
  next.finish();
  owner.close();
});

test('a mismatched late reply cannot settle a new keyed call, while legacy replies remain compatible', async () => {
  let receive;
  const sent = [];
  const client = kit.createHostClient(
    {
      send: (message) => sent.push(message),
      subscribe: (listener) => {
        receive = listener;
        return () => {};
      },
    },
    { callKey: (id) => `current:${id}` },
  );
  const current = client.call('/api/current');
  const request = sent[0];
  receive({
    lwyHost: kit.HOST_PROTOCOL,
    kind: 'reply',
    id: request.id,
    callKey: 'previous:1',
    ok: true,
    result: 'obsolete',
  });
  receive({
    lwyHost: kit.HOST_PROTOCOL,
    kind: 'reply',
    id: request.id,
    callKey: request.callKey,
    ok: true,
    result,
  });
  assert.deepEqual(await current, result);
  const legacy = client.call('/api/legacy');
  receive({ lwyHost: kit.HOST_PROTOCOL, kind: 'reply', id: sent.at(-1).id, ok: true, result });
  assert.deepEqual(await legacy, result);
  client.close();
});

test('a failed reply delivery closes its generation and releases the settled execution slot', async () => {
  const owner = kit.createHostCallOwner({ capacity: 1 });
  let receive;
  const server = kit.createHostServer(
    {
      subscribe(listener) {
        receive = listener;
        return () => {};
      },
      send() {
        throw new Error('synthetic channel failure');
      },
    },
    { call: async () => result },
    owner,
  );
  receive({
    lwyHost: kit.HOST_PROTOCOL,
    kind: 'request',
    method: 'call',
    id: 1,
    callKey: 'failed:1',
    args: ['/api/fixture', {}],
  });
  // Drain the promise turn, including the handler's actual settlement and delivery failure.
  await new Promise((resolve) => setImmediate(resolve));
  const recovered = owner.open().begin(1, 'recovered:1');
  recovered.finish();
  server.close();
  owner.close();
});
