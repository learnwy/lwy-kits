// A page's one source of randomness when its output must be reproducible from a seed (a
// simulation, placeholder text): Mulberry32 (Tommy Ettinger, public domain), a 32-bit generator
// with a full 2³² period. It is not for secrets. Text seeds are hashed with 32-bit FNV-1a over
// their UTF-8 bytes.

/** A source of uniform numbers in [0, 1); a seeded one repeats its sequence for its seed. */
export type Random = () => number;

const encoder = new TextEncoder();

/** 32-bit FNV-1a of the seed text's UTF-8 bytes. */
export function hashSeed(text: string): number {
  let hash = 0x811c9dc5;
  for (const byte of encoder.encode(text)) {
    hash ^= byte;
    hash = Math.imul(hash, 0x01000193);
  }
  return hash >>> 0;
}

/** A Mulberry32 generator: each call returns the next number in [0, 1). */
export function mulberry32(seed: number): Random {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let value = state;
    value = Math.imul(value ^ (value >>> 15), value | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
  };
}

/** A generator seeded by text: the same text always yields the same sequence. */
export function randomFromSeed(text: string): Random {
  return mulberry32(hashSeed(text));
}

/** A uniform number in [low, high). */
export function uniform(random: Random, low: number, high: number): number {
  return low + (high - low) * random();
}

/** A uniform integer from `min` to `max`, both included. */
export function between(random: Random, min: number, max: number): number {
  return min + Math.floor(random() * (max - min + 1));
}

/** One item of a non-empty list. */
export function pick<T>(random: Random, items: readonly T[]): T {
  return items[Math.floor(random() * items.length)];
}

/**
 * The seed after `seed`: derived from it, so "new seed" is itself reproducible and needs no
 * ambient randomness. Six base-36 characters.
 */
export function nextSeed(seed: string): string {
  const value = Math.floor(randomFromSeed(`next:${seed}`)() * 36 ** 6);
  return value.toString(36).padStart(6, '0');
}
