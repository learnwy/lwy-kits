// `pnpm run generate`: rewrite every lwy-design output this repository commits. Run it after
// bumping `libs/design`; `tests/design-outputs.test.mjs` fails until the files match.
import { join } from 'node:path';
import { designOutputs, root, writeDesignOutput } from './design-outputs.mjs';

for (const [bin, output, path] of designOutputs) {
  process.stdout.write(writeDesignOutput(bin, output, join(root, path)));
}
