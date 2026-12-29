import assert from 'node:assert/strict';
import { after, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { createServer } from 'vite';

const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('..', import.meta.url)),
});
after(() => loader.close());

const {
  createPluginEventBus,
  createScopedPluginCapabilities,
  definePlugin,
  isLwyPlugin,
  matchPluginView,
  registerWebRuntime,
  requireWebRuntimeModule,
  resolvePluginText,
  tabSubPath,
} = await loader.load('/src/index.ts');

const StubOverview = () => null;
const StubModels = () => null;
const StubProviderDetail = () => null;

describe('@learnwy/plugin-sdk', () => {
  it('validates and freezes definePlugin manifests and resolves bilingual labels', () => {
    const plugin = definePlugin({
      id: 'demo-gateway',
      title: { en: 'Model Gateway', 'zh-Hans': '模型网关' },
      tabs: [
        { id: 'overview', label: { en: 'Overview', 'zh-Hans': '概览' }, render: StubOverview },
        { id: 'models', label: { en: 'Models', 'zh-Hans': '模型' }, render: StubModels },
      ],
      routes: [{ pattern: 'models/:modelId', tabId: 'models', render: StubProviderDetail }],
    });

    assert.equal(isLwyPlugin(plugin), true);
    assert.equal(isLwyPlugin({ id: 'x' }), false);
    assert.equal(resolvePluginText(plugin.title, 'zh-CN'), '模型网关');
    assert.equal(resolvePluginText(plugin.title, 'en'), 'Model Gateway');
    assert.equal(tabSubPath(plugin.tabs[0], 0), '');
    assert.equal(tabSubPath(plugin.tabs[1], 1), 'models');

    const rootMatch = matchPluginView(plugin, '');
    assert.equal(rootMatch.activeTabId, 'overview');
    assert.equal(rootMatch.Component, StubOverview);

    const tabMatch = matchPluginView(plugin, 'models');
    assert.equal(tabMatch.activeTabId, 'models');
    assert.equal(tabMatch.Component, StubModels);

    const deepMatch = matchPluginView(plugin, 'models/deepseek-v3');
    assert.equal(deepMatch.activeTabId, 'models');
    assert.equal(deepMatch.Component, StubProviderDetail);
    assert.deepEqual(deepMatch.params, { modelId: 'deepseek-v3' });
  });

  it('attaches scoped tokens, strips caller Authorization, and refreshes once on 401', async () => {
    let clockMs = 1_000_000;
    let mintedCount = 0;
    const seenAuthHeaders = [];

    const { apiSession, store } = createScopedPluginCapabilities({
      extensionId: 'demo-ext',
      now: () => clockMs,
      mintToken: async () => {
        mintedCount += 1;
        return { token: `scoped-${mintedCount}`, expires_in: 3600 };
      },
      fetchImpl: async (input, init) => {
        const auth = new Headers(init?.headers).get('Authorization');
        seenAuthHeaders.push(`${input}:${auth}`);
        if (auth === 'Bearer scoped-1' && String(input).includes('/needs-refresh')) {
          return new Response('{"code":"unauthorized"}', { status: 401 });
        }
        return new Response('{"ok":true}', {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        });
      },
    });

    const first = await apiSession.request('base', '/api/demo-ext/ping', {
      headers: { Authorization: 'Bearer leaked-caller-token' },
    });
    assert.equal(first.status, 200);
    assert.equal(mintedCount, 1);
    assert.deepEqual(seenAuthHeaders, ['/api/demo-ext/ping:Bearer scoped-1']);

    const retried = await apiSession.request('base', '/api/demo-ext/needs-refresh');
    assert.equal(retried.status, 200);
    assert.equal(mintedCount, 2);

    const doc = await store.get('prefs');
    assert.deepEqual(doc, { ok: true });
    clockMs += 4_000_000;
    await store.set('prefs', { view: 'table' });
    assert.equal(mintedCount, 3);
  });

  it('dispatches typed events and registers singleton runtime modules', () => {
    const bus = createPluginEventBus();
    const received = [];
    const off = bus.on('nav.badge', (payload) => received.push(payload.badge));
    bus.emit('nav.badge', { badge: 5 });
    off();
    bus.emit('nav.badge', { badge: 9 });
    assert.deepEqual(received, [5]);

    const sentinel = { version: '19.3.1' };
    registerWebRuntime({ react: sentinel });
    assert.equal(requireWebRuntimeModule('react'), sentinel);
  });
});
