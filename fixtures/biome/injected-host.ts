// Fixture for `make check`: the no-ambient-clock and no-raw-local-storage plugins accept this
// module. It converts given times (`new Date(value)`, `Date.UTC`, `Date.parse`) and stores
// through an injected storage whose key comes from a registry; a property merely named
// `localStorage` on another object is not the browser's.

export interface Clock {
  now(): number;
}

export interface KeyValueStore {
  getItem(key: string): string | null;
}

const storageKeys = { filters: 'app-filters' } as const;

export function dayOf(clock: Clock): string {
  return new Date(clock.now()).toISOString().slice(0, 10);
}

export function epochOf(text: string): number {
  return Number.isNaN(Date.parse(text)) ? Date.UTC(1970, 0, 1) : Date.parse(text);
}

export function savedFilters(store: KeyValueStore): string | null {
  return store.getItem(storageKeys.filters);
}

export function describeOptions(options: { localStorage: boolean }): string {
  return options.localStorage ? 'persisted' : 'memory';
}
