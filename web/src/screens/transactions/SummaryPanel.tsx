import type { CategoryTotal, Summary } from '../../api/client';
import { CategoryTotals, type CategoryTotalLine } from '../../components/CategoryTotals';
import { Figures } from '../../components/Figures';
import { Panel } from '../../components/Panel';
import { fillText, formatCounted, formatDate, formatMoney, formatShare } from '../../format';
import { messages } from '../../messages';

const copy = messages.transactions.summary;

/** The dates of the oldest and of the newest movement. */
export type Period = { from: string; to: string };

type Side = 'spending' | 'income';

function linesOf(
  totals: readonly CategoryTotal[],
  side: Side,
  uncategorizedId: string | undefined,
): CategoryTotalLine[] {
  const largest = Math.max(...totals.map(({ total_cents }) => total_cents));
  // A side whose total is zero has no shares.
  const hasShares = totals.some(({ share_basis_points }) => share_basis_points !== 0);
  return totals.map(({ category_id, category_name, total_cents, share_basis_points }) => ({
    id: category_id,
    name: category_name,
    kind: category_id === uncategorizedId ? 'uncategorized' : side,
    total: formatMoney(total_cents),
    share: hasShares ? formatShare(share_basis_points) : undefined,
    size: largest > 0 ? total_cents / largest : 0,
  }));
}

/** What came in, what went out and to which categories. */
export function SummaryPanel({
  summary,
  period,
  uncategorizedId,
}: {
  /** Undefined while it is on its way. */
  summary: Summary | undefined;
  /** What the figures cover; undefined while there is no movement. */
  period: Period | undefined;
  /** The category of what has none yet, which has a line on both sides. */
  uncategorizedId: string | undefined;
}) {
  const money = (cents: number | undefined) =>
    cents === undefined ? <span className="skeleton" /> : formatMoney(cents);
  const uncategorized = summary?.uncategorized.transaction_count ?? 0;
  const internal = summary?.internal_transfers.transaction_count ?? 0;

  const totals = (side: Side, caption: string, empty: string, lines?: readonly CategoryTotal[]) => (
    <CategoryTotals
      side={side}
      caption={caption}
      headers={{ category: messages.transactions.list.category, total: copy.total }}
      loading={!lines}
      lines={lines ? linesOf(lines, side, uncategorizedId) : []}
      empty={empty}
    />
  );
  return (
    <Panel heading={copy.heading}>
      <Figures
        figures={[
          {
            label: copy.balance,
            value: money(summary?.balance_cents),
            note:
              period &&
              fillText(period.from === period.to ? copy.day : copy.period, {
                from: formatDate(period.from),
                to: formatDate(period.to),
              }),
            featured: true,
          },
          { label: copy.income, value: money(summary?.income_cents), direction: 'in' },
          { label: copy.spending, value: money(summary?.spending_cents), direction: 'out' },
        ]}
      />
      {(internal > 0 || uncategorized > 0) && (
        <div className="notes">
          {internal > 0 && <p>{formatCounted(internal, copy.internalTransfers)}</p>}
          {uncategorized > 0 && <p>{formatCounted(uncategorized, copy.uncategorized)}</p>}
        </div>
      )}
      <div className="sides">
        {totals('spending', copy.spendingByCategory, copy.noSpending, summary?.spending_by_category)}
        {totals('income', copy.incomeByCategory, copy.noIncome, summary?.income_by_category)}
      </div>
    </Panel>
  );
}
