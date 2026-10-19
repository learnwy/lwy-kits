// One climb from src/ reaches the bundle root, which is no longer a bundle source.
// rejects: plugin no-foreign-bundle-import
export { version } from '../package.json';
