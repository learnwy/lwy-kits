// The browser storage owner: the one module that touches `localStorage`, and the typed key that
// every read and write names. Each app declares its keys once, in one registry module, through
// `defineStorageKeys`; a key is never a literal at the call site, and code outside this module
// never reaches `localStorage` itself (the `no-raw-local-storage` lint).

import { type Host, hasNativeHost, isFramed, pageHost } from '@lwy/host';

declare const storageKeyBrand: unique symbol;

/**
 * A `localStorage` key declared in an owned registry. The value is the stored key string, which
 * stays stable across releases: renaming it orphans what people already saved.
 */
export type StorageKey = string & { readonly [storageKeyBrand]: true };

/** Declares an app's storage keys: `export const appStorageKeys = defineStorageKeys({ … })`. */
export function defineStorageKeys<T extends Readonly<Record<string, string>>>(
  keys: T,
): { readonly [K in keyof T]: StorageKey } {
  return keys as unknown as { readonly [K in keyof T]: StorageKey };
}

/** The keys the kit itself stores: the daemon token and the presentation preferences. */
export const kitStorageKeys = defineStorageKeys({
  token: 'lwy-token',
  theme: 'lwy-theme',
  palette: 'lwy-palette',
  layout: 'lwy-layout',
  language: 'lwy-language',
  region: 'lwy-region',
  timeZone: 'lwy-time-zone',
  currency: 'lwy-currency',
  measurement: 'lwy-measurement',
  temperature: 'lwy-temperature',
  hourCycle: 'lwy-hour-cycle',
  weekStart: 'lwy-week-start',
});

/**
 * The host's per-extension store when this document is framed by a host (the console frames
 * extension pages sandboxed, where `localStorage` throws), else `undefined`. Keys are the same
 * strings a top-level open keeps in `localStorage`; the store admits `[A-Za-z0-9._-]{1,64}`.
 */
export function hostStore(): Host['store'] | undefined {
  if (hasNativeHost() || !isFramed()) return undefined;
  return pageHost()?.store;
}

/** The document's `localStorage`, or `undefined` where the browser blocks it. */
export function browserStorage(): Storage | undefined {
  try {
    // biome-ignore lint/plugin: the storage owner is where `localStorage` is reached
    return window.localStorage;
  } catch {
    return undefined;
  }
}
