import type { CategoryTotal, Summary } from '../../api/client';
import { ButtonLink } from '../../components/Button';
import { CategoryTotals } from '../../components/CategoryTotals';
import { Figures } from '../../components/Figures';
import { MissingPurchases } from '../../components/MissingPurchases';
import { Panel } from '../../components/Panel';
import { fillText, formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';
import { movementsOf } from './address';
import { categoryLines } from './categoryLines';
import { InternalTransfers, type CardPurchases } from './InternalTransfers';

const copy = messages.transactions.summary;

type Side = 'spending' | 'income';

/** The dates of the oldest and of the newest movement. */
function periodOf({ first_movement_date: from, last_movement_date: to }: Partial<Summary>): string | undefined {
  if (!from || !to) {
    return undefined;
  }
  return fillText(from === to ? copy.day : copy.period, { from: formatDate(from), to: formatDate(to) });
}

/** What came in, what went out and to which categories. */
export function SummaryPanel({
  summary,
  accountId,
  cardPurchases,
  refreshing = false,
}: {
  /** Undefined while it is on its way. */
  summary: Summary | undefined;
  /** The account it is limited to: the links lead to its movements only. */
  accountId?: string;
  cardPurchases?: CardPurchases;
  /** What is shown is of another account, and about to be replaced. */
  refreshing?: boolean;
}) {
  const money = (cents: number | undefined) =>
    cents === undefined ? <span className="skeleton" /> : formatMoney(cents);
  const uncategorized = summary?.uncategorized.transaction_count ?? 0;
  // What has no category yet can be on either side.
  const uncategorizedId = [...(summary?.spending_by_category ?? []), ...(summary?.income_by_category ?? [])].find(
    ({ category_kind }) => category_kind === 'uncategorized',
  )?.category_id;

  const totals = (side: Side, caption: string, empty: string, lines?: readonly CategoryTotal[]) => (
    <CategoryTotals
      side={side}
      caption={caption}
      headers={{ category: messages.transactions.list.category, total: copy.total }}
      loading={!lines}
      lines={lines ? categoryLines(lines, { accountId }) : []}
      empty={empty}
    />
  );
  return (
    <Panel heading={copy.heading}>
      <div className={refreshing ? 'summary summary--refreshing' : 'summary'} aria-busy={refreshing || undefined}>
        <Figures
          figures={[
            {
              label: copy.balance,
              value: money(summary?.balance_cents),
              note: summary && periodOf(summary),
              featured: true,
            },
            { label: copy.income, value: money(summary?.income_cents), direction: 'in' },
            { label: copy.spending, value: money(summary?.spending_cents), direction: 'out' },
          ]}
        />
        {summary && summary.internal_transfers.transaction_count > 0 && (
          <InternalTransfers
            totals={summary.internal_transfers}
            cardPurchases={cardPurchases}
            older={summary.older_card_payments}
          />
        )}
        {/* A card whose own movements have no payment: its purchases are missing all the same. */}
        {summary?.internal_transfers.transaction_count === 0 && summary.older_card_payments && (
          <div className="notes">
            <MissingPurchases payments={summary.older_card_payments} />
          </div>
        )}
        {uncategorized > 0 && (
          <div className="notes notes__action">
            <p>{formatCounted(uncategorized, copy.uncategorized)}</p>
            {uncategorizedId !== undefined && (
              <ButtonLink to={movementsOf({ categoryId: uncategorizedId, accountId })} variant="secondary" icon="tag">
                {formatCounted(uncategorized, copy.categorize)}
              </ButtonLink>
            )}
          </div>
        )}
        <div className="sides">
          {totals('spending', copy.spendingByCategory, copy.noSpending, summary?.spending_by_category)}
          {totals('income', copy.incomeByCategory, copy.noIncome, summary?.income_by_category)}
        </div>
      </div>
    </Panel>
  );
}
