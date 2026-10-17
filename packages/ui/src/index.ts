// @lwy/ui top-level barrel — components, hooks, effects (clipboard, download), errors, and the
// `Outcome` result type (also its own framework-free subpath, `@lwy/ui/outcome`).
// Import styles.css separately at the app entry:
//   import '@lwy/ui/styles.css';
// Tailwind v4 config is CSS-first (@theme in styles.css), so there is no JS preset to apply —
// apps just add `@lwy/ui/src/**` to their Tailwind content globs (see each app's vite setup).
export * from './components';
export * from './hooks';
export * from './effects';
export * from './errors';
export * from './outcome';
export * from './time';
