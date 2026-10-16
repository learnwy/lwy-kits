// A bundle entry: the kit, React, its own folders, and one climb to the bundle root.
export { StrictMode } from 'react';
export { createRoot } from 'react-dom/client';
export { jsx } from 'react/jsx-runtime';
export { PageFrame } from '@lwy/ui';
export { countries } from '@lwy/presentation/countries';
export { entity } from './entity';
export { part } from './entity/part';
export { version } from '../package.json';
