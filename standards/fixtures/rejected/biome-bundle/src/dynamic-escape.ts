// A dynamic import is checked like a static one.
// rejects: plugin no-foreign-bundle-import
export const load = () => import('../../outside');
