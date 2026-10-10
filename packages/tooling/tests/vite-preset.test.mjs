import assert from 'node:assert/strict';
import { test } from 'node:test';
import { embeddedAppConfig } from '@lwy/tooling/vite-preset';

test('an embedded app emits predictable asset names under the host base, in one stylesheet', () => {
  const plugins = [{ name: 'react' }, { name: 'tailwind' }];
  const config = embeddedAppConfig({ base: '/canteen-app/', plugins });
  assert.equal(config.base, '/canteen-app/');
  assert.equal(config.plugins, plugins);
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
