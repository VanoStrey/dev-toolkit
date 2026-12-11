import { describe, expect, it } from 'vitest';
import { euclideanRhythm, rotatePattern } from './euclidean';

function toBitString(pattern: boolean[]): string {
  return pattern.map((v) => (v ? '1' : '0')).join('');
}

describe('euclideanRhythm', () => {
  it('handles edge cases (0 steps, 0 pulses, full pulses)', () => {
    expect(euclideanRhythm(3, 0)).toEqual([]);
    expect(euclideanRhythm(0, 5)).toEqual([false, false, false, false, false]);
    expect(euclideanRhythm(5, 5)).toEqual([true, true, true, true, true]);
    expect(euclideanRhythm(8, 4)).toEqual([true, true, true, true]);
  });

  it('generates classic tresillo E(3, 8)', () => {
    expect(toBitString(euclideanRhythm(3, 8))).toBe('10010010');
  });

  it('generates classic cinquillo E(5, 8)', () => {
    expect(toBitString(euclideanRhythm(5, 8))).toBe('10110110');
  });

  it('generates E(5, 16) bossa nova necklace', () => {
    expect(toBitString(euclideanRhythm(5, 16))).toBe('1001001001001000');
  });

  it('rotates patterns circularly (including negative rotations)', () => {
    const base = euclideanRhythm(3, 8);
    expect(toBitString(rotatePattern(base, 1))).toBe('01001001');
    expect(toBitString(rotatePattern(base, -1))).toBe('00100101');
    expect(toBitString(rotatePattern(base, 8))).toBe(toBitString(base));
  });
});
