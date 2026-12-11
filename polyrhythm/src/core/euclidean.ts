/**
 * Generates a Euclidean rhythm E(pulses, steps) using Björklund's algorithm,
 * optionally rotated by `rotation` steps (positive = shift right / later).
 */
export function euclideanRhythm(
  pulses: number,
  steps: number,
  rotation = 0,
): boolean[] {
  const n = Math.max(0, Math.floor(steps));
  if (n === 0) return [];

  const k = Math.max(0, Math.min(n, Math.floor(pulses)));
  if (k === 0) return Array<boolean>(n).fill(false);
  if (k === n) return Array<boolean>(n).fill(true);

  let counts: boolean[][] = Array.from({ length: k }, () => [true]);
  let remainder: boolean[][] = Array.from({ length: n - k }, () => [false]);

  while (remainder.length > 1) {
    const minLen = Math.min(counts.length, remainder.length);
    const nextCounts: boolean[][] = [];
    for (let i = 0; i < minLen; i++) {
      nextCounts.push([...counts[i], ...remainder[i]]);
    }
    const nextRemainder =
      counts.length > minLen
        ? counts.slice(minLen)
        : remainder.slice(minLen);
    counts = nextCounts;
    remainder = nextRemainder;
  }

  const pattern = [...counts, ...remainder].flat();
  return rotatePattern(pattern, rotation);
}

export function rotatePattern(pattern: boolean[], rotation: number): boolean[] {
  const n = pattern.length;
  if (n === 0) return [];
  const shift = ((Math.floor(rotation) % n) + n) % n;
  if (shift === 0) return [...pattern];
  return [...pattern.slice(n - shift), ...pattern.slice(0, n - shift)];
}
