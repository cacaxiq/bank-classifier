import { expect, test } from 'vitest';
import type { CategoryTotal } from '../../api/client';
import { categoryLines } from './categoryLines';

const total = (total_cents: number, share_basis_points: number): CategoryTotal => ({
  category_id: String(total_cents),
  category_name: 'Uma',
  category_kind: 'spending',
  total_cents,
  share_basis_points,
  transaction_count: 1,
  fixed_commitment: false,
});
const shares = (...totals: CategoryTotal[]) => categoryLines(totals, {}).map(({ share }) => share);

test('more given back than spent: the amounts, and no share', () => {
  expect(shares(total(3000, -6000), total(-8000, 16_000))).toEqual([undefined, undefined]);
  expect(shares(total(3000, 0), total(-3000, 0))).toEqual([undefined, undefined]);
  // One line below zero in a side above it still has its part.
  expect(shares(total(12_000, 12_000), total(-2000, -2000))).toEqual(['120%', '-20%']);
});

test('a share too small for a basis point is not nothing', () => {
  expect(shares(total(2_500_000, 10_000), total(100, 0), total(0, 0))).toEqual(['100%', '<1%', '0%']);
});
