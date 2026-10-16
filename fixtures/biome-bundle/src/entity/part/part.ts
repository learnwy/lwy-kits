// Two folders below src/: three climbs still end at the bundle root.
export { entity } from '..';
export { other } from '../../other';
export { shell } from '../../../shell.html';
export const part = 'part';
export const loadOther = () => import('../../other');
