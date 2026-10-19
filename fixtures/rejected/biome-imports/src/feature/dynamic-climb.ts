// A dynamic import is checked like a static one.
// rejects: plugin no-parent-import
export const load = () => import('../other');
