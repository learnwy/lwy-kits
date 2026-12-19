/**
 * The lwy host API, version 1 (arch/21). An extension page talks to "the host" — the web app's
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
 * The wire data types, and the daemon's shared shapes (the error body, the extension registry,
 * scoped tokens), are generated from the Rust contract types in lwy-design's `lwy-wire`;
 * {@link readDaemonError} reads any failed daemon response into one {@link DaemonError}.
 *
 * @module
 */

export * from './client';
export * from './transport/browser';
export * from './transport/client';
export * from './content';
export * from './daemon-error';
export * from './daemon-wire.generated';
export * from './host-wire.generated';
export * from './records-wire.generated';
export * from './transport/server';
export * from './types';
