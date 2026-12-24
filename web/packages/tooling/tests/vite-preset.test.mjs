import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { appAlias, embeddedAppConfig, semanticChunkName } from '@learnwy/tooling/vite-preset';

test('an embedded app emits semantic hashed chunks and split CSS under the host base', () => {
  const plugins = [{ name: 'react' }, { name: 'tailwind' }];
  const config = embeddedAppConfig({ base: '/demo-app/', plugins });
  assert.equal(config.base, '/demo-app/');
  // The app alias resolver first, then the app's own plugins as given.
  assert.equal(config.plugins[0].name, 'lwy-app-alias');
  assert.deepEqual(config.plugins.slice(1), plugins);
  // A web worker is bundled with its own plugins, which resolve the alias as well.
  assert.deepEqual(
    config.worker.plugins().map((plugin) => plugin.name),
    ['lwy-app-alias'],
  );
  assert.equal(config.build.outDir, 'dist');
  assert.equal(config.build.emptyOutDir, true);
  assert.equal(config.build.target, 'es2020');
  assert.equal(config.build.cssCodeSplit, true);
  const { output } = config.build.rollupOptions;
  assert.equal(output.entryFileNames, 'assets/[name]-[hash:8].js');
  assert.equal(output.assetFileNames, 'assets/[name]-[hash:8][extname]');
  assert.equal(typeof output.chunkFileNames, 'function');
  assert.equal(
    output.chunkFileNames({
      name: 'index',
      facadeModuleId: '/repo/apps/lwy/src/pages/ai-usage/index.ts',
    }),
    'assets/page-ai-usage-[hash:8].js',
  );
  assert.equal(output.manualChunks('/repo/node_modules/react-dom/index.js'), 'vendor-react');
  assert.equal(
    output.manualChunks('/repo/node_modules/react-router-dom/index.js'),
    'vendor-router',
  );
  assert.equal(output.manualChunks('/repo/libs/web/packages/ui/src/index.ts'), 'vendor-kit');
  assert.equal(
    output.manualChunks('/repo/node_modules/prettier/standalone.js'),
    'vendor-formatters',
  );
  assert.equal(output.manualChunks('/repo/apps/lwy/src/pages/today/today.tsx'), undefined);
});

test('semanticChunkName replaces barrel index names with directory-derived names', () => {
  assert.equal(
    semanticChunkName({
      name: 'index',
      facadeModuleId: '/repo/src/features/utilities/json/index.ts',
    }),
    'util-json',
  );
  assert.equal(
    semanticChunkName({
      name: 'index',
      facadeModuleId: '/repo/src/features/life/finance/index.ts',
    }),
    'life-finance',
  );
  assert.equal(
    semanticChunkName({
      name: 'index',
      facadeModuleId: '/repo/src/features/ai-profiles/index.ts',
    }),
    'feat-ai-profiles',
  );
  assert.equal(
    semanticChunkName({ name: 'devices', facadeModuleId: '/repo/src/pages/devices/devices.tsx' }),
    'devices',
  );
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
