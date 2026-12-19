// `node --import @learnwy/tooling/ts-resolve --test ...`: registers the extensionless TypeScript
// resolve hook (`ts-resolve.mjs`) before the tests load.
import { register } from 'node:module';

register('./ts-resolve.mjs', import.meta.url);
