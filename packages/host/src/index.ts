/**
 * The lwy host API, version 1 (arch/21). An extension page talks to "the host" — the console
 * shell around its iframe today, a native web view tomorrow — through one small, versioned
 * surface, and never holds a daemon token: every daemon call is made by the host with a token
 * scoped to that one extension.
 *
 * Two halves share one wire protocol over `postMessage`-shaped channels:
 * - `createHostClient` / `connectHost` run inside the page and expose a {@link Host}.
 * - `createHostServer` / `serveHostInIframe` run in the shell and answer with {@link HostHandlers}.
 *
 * The channel abstraction ({@link HostChannel}) is deliberately tiny so both halves are testable
 * without a browser and a different transport (a WebKit message handler) is one more adapter.
 *
 * @module
 */

export * from './browser';
export * from './client';
export * from './server';
export * from './types';
