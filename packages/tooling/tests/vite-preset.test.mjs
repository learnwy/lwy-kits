import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { appAlias, embeddedAppConfig } from '@learnwy/tooling/vite-preset';

test('an embedded app emits predictable asset names under the host base, in one stylesheet', () => {
  const plugins = [{ name: 'react' }, { name: 'tailwind' }];
  const config = embeddedAppConfig({ base: '/canteen-app/', plugins });
  assert.equal(config.base, '/canteen-app/');
  // The app alias resolver first, then the app's own plugins as given.
  assert.equal(config.plugins[0].name, 'lwy-app-alias');
  assert.deepEqual(config.plugins.slice(1), plugins);
  // A web worker is bundled with its own plugins, which resolve the alias as well.
  assert.deepEqual(
    config.worker.plugins().map((plugin) => plugin.name),
    ['lwy-app-alias'],
  );
  assert.deepEqual(config.build, {
    outDir: 'dist',
    emptyOutDir: true,
    target: 'es2020',
    cssCodeSplit: false,
    rollupOptions: {
      output: {
        entryFileNames: 'assets/[name].js',
        chunkFileNames: 'assets/[name].js',
        assetFileNames: 'assets/[name][extname]',
      },
    },
  });
});

test('the app alias resolves @/ against the importer’s own package and leaves the rest', async () => {
  const app = new URL('./fixtures/ts-resolve-app/', import.meta.url);
  const importer = fileURLToPath(new URL('src/page/main.ts', app));
  const asked = [];
  const context = {
    resolve: async (id) => {
      asked.push(id);
      return { id };
    },
  };
  const plugin = appAlias();
  assert.deepEqual(await plugin.resolveId.call(context, '@/util/value', importer), {
    id: fileURLToPath(new URL('src/util/value', app)),
  });
  assert.equal(await plugin.resolveId.call(context, './x', importer), null);
  assert.equal(await plugin.resolveId.call(context, '@learnwy/ui', importer), null);
  assert.equal(await plugin.resolveId.call(context, '@/x', undefined), null);
  // Only the alias reached Vite's resolver.
  assert.deepEqual(asked, [fileURLToPath(new URL('src/util/value', app))]);
});
