// A bundle entry: the kit, React, a module in its own folder, and its own sources through `@/`.
import { entity } from '@/entity';
import { part } from '@/entity/part';

export { StrictMode } from 'react';
export { createRoot } from 'react-dom/client';
export { jsx } from 'react/jsx-runtime';
export { PageFrame } from '@learnwy/ui';
export { countries } from '@learnwy/presentation/countries';
export { main } from './main-entry';
export const parts = [entity, part];
