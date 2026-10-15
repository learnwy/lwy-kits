// The runtime moved to `@lwy/presentation`. This path stays as a re-export because product tests
// import it by file URL (lwy `web/tests/*`); remove it once they import `@lwy/presentation`.
export { translate } from '@lwy/presentation';
