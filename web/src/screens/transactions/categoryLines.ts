import type { CategoryTotal } from '../../api/client';
import type { CategoryTotalLine } from '../../components/CategoryTotals';
import { formatMoney, formatShare, formatShares } from '../../format';
import { movementsOf, type Limits } from './address';

/**
 * The lines of `CategoryTotals`, each with the way to its movements. `limits`:
 * what the totals are of, so that the movements are the same ones. `side`:
 * what has no category is on both sides, and with this only what goes in or
 * out is shown.
 */
export function categoryLines(
  totals: readonly CategoryTotal[],
  limits: Pick<Limits, 'accountId' | 'from' | 'to'>,
  side?: Limits['direction'],
): CategoryTotalLine[] {
  const largest = Math.max(...totals.map(({ total_cents }) => total_cents));
  // When more was given back than spent, parts of the whole would have the sense turned.
  const shares =
    totals.reduce((sum, { total_cents }) => sum + total_cents, 0) > 0
      ? formatShares(totals.map(({ share_basis_points }) => share_basis_points))
      : undefined;
  /** Less than half of a basis point arrives as zero, and is still something. */
  const shareOf = (index: number) =>
    totals[index]!.total_cents > 0 && totals[index]!.share_basis_points === 0 ? formatShare(1) : shares?.[index];
  return totals.map(({ category_id, category_name, category_kind, total_cents }, index) => ({
    id: category_id,
    name: category_name,
    kind: category_kind,
    to: movementsOf({
      ...limits,
      categoryId: category_id,
      direction: category_kind === 'uncategorized' ? side : undefined,
    }),
    total: formatMoney(total_cents),
    share: shares && shareOf(index),
    size: largest > 0 ? total_cents / largest : 0,
  }));
}
