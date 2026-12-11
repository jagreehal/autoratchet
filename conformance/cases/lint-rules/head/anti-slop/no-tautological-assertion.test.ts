import { expect, test } from 'vitest';

test('adds', () => {
  expect(true).toBe(true);
  expect(1 + 1).toBe(2);
  expect(add(1, 2)).toBe(3);
});
