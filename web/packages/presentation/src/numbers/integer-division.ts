// Integer division that stays exact: rounding a quotient once, and sharing a total in proportion
// to weights so the parts add up to it to the unit. Money, durations, and splits use these on
// whole minor units, milliseconds, or seconds.

/**
 * `numerator / denominator` rounded to a whole number, halves away from zero (`5 / 2` → 3,
 * `-5 / 2` → -3, `1499 / 1000` → 1). The denominator is positive. A `number` pair must be safe
 * integers; a `bigint` pair is exact at any size and returns a `bigint`.
 */
export function divideHalfUp(numerator: number, denominator: number): number;
export function divideHalfUp(numerator: bigint, denominator: bigint): bigint;
export function divideHalfUp(numerator: number | bigint, denominator: number | bigint) {
  if (typeof numerator === 'bigint' && typeof denominator === 'bigint') {
    const magnitude = numerator < 0n ? -numerator : numerator;
    let quotient = magnitude / denominator;
    if ((magnitude % denominator) * 2n >= denominator) quotient += 1n;
    return numerator < 0n ? -quotient : quotient;
  }
  const n = Number(numerator);
  const d = Number(denominator);
  const magnitude = Math.abs(n);
  const remainder = magnitude % d;
  const quotient = (magnitude - remainder) / d + (remainder * 2 >= d ? 1 : 0);
  return n < 0 && quotient !== 0 ? -quotient : quotient;
}

/**
 * `total` (a whole, non-negative number of units) shared across `weights` (whole, non-negative)
 * in proportion to them, in whole units that add up to `total` exactly: each part is the floor
 * of its exact share, and the units left over go one each to the largest remainders, the
 * earlier weight first on a tie (the largest remainder method). The products are taken in
 * `bigint`, so large totals stay exact. All zeros when every weight is zero.
 */
export function allocate(total: number, weights: readonly number[]): number[] {
  const sum = weights.reduce((a, b) => a + b, 0);
  if (sum === 0 || total === 0) return weights.map(() => 0);
  const products = weights.map((weight) => BigInt(total) * BigInt(weight));
  const shares = products.map((product) => Number(product / BigInt(sum)));
  const remainders = products.map((product) => product % BigInt(sum));
  let left = total - shares.reduce((a, b) => a + b, 0);
  const order = remainders
    .map((remainder, index) => ({ remainder, index }))
    .sort((a, b) =>
      a.remainder === b.remainder ? a.index - b.index : a.remainder > b.remainder ? -1 : 1,
    );
  for (const { index } of order) {
    if (left === 0) break;
    shares[index] += 1;
    left -= 1;
  }
  return shares;
}
