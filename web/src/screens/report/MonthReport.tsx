import { useId, type ReactNode } from 'react';
import { Link } from 'react-router';
import type { Account, CategoryTotal, Summary } from '../../api/client';
import { ButtonLink } from '../../components/Button';
import { CategoryTotals, type CategoryTotalLine } from '../../components/CategoryTotals';
import { Figures } from '../../components/Figures';
import { FilledText } from '../../components/FilledText';
import { MissingPurchases } from '../../components/MissingPurchases';
import { NoValue } from '../../components/NoValue';
import { Panel } from '../../components/Panel';
import { fillText, formatCount, formatCounted, formatDate, formatMoney, formatMonth, formatShare } from '../../format';
import { messages } from '../../messages';
import { AccountsBehind } from '../AccountsBehind';
import { movementsOf, type Limits } from '../transactions/address';
import { categoryLines } from '../transactions/categoryLines';

const copy = messages.report;
const { period, day } = messages.transactions.summary;

/** The places where most was spent, each with the way to its movements. */
function groupLines(groups: Summary['top_spending_groups'], scope: Limits): CategoryTotalLine[] {
  const largest = groups[0]?.total_cents ?? 0;
  return groups.map(({ group_id, name, transaction_count, total_cents }) => ({
    id: group_id,
    name,
    to: movementsOf({ ...scope, groupId: group_id, direction: 'out', countedAs: 'counted' }),
    total: formatMoney(total_cents),
    count: {
      text: formatCount(transaction_count),
      unit: transaction_count === 1 ? copy.groups.unit.one : copy.groups.unit.other,
    },
    size: largest > 0 ? total_cents / largest : 0,
  }));
}

const uncategorizedIn = ({ spending_by_category, income_by_category }: Summary) =>
  [...spending_by_category, ...income_by_category].find(({ category_kind }) => category_kind === 'uncategorized')
    ?.category_id;

/** What is missing in the month, or still to be done. Nothing when there is nothing to say. */
function ToKnow({ summary, scope, accounts }: { summary: Summary; scope: Limits; accounts: readonly Account[] }) {
  const headingId = useId();
  const { transaction_count: count, in_cents, out_cents } = summary.uncategorized;
  const categoryId = uncategorizedIn(summary);
  if (count === 0 && !summary.older_card_payments && summary.accounts_behind.length === 0) {
    return null;
  }
  const amount = (cents: number, direction: 'in' | 'out') =>
    categoryId === undefined ? (
      formatMoney(cents)
    ) : (
      <Link to={movementsOf({ ...scope, categoryId, direction })}>{formatMoney(cents)}</Link>
    );
  return (
    <section className="report__know" aria-labelledby={headingId}>
      <h2 className="visually-hidden" id={headingId}>
        {copy.toKnow}
      </h2>
      {count > 0 && (
        <div className="notes notes__action">
          <p>
            <FilledText
              text={fillText(count === 1 ? copy.uncategorized.one : copy.uncategorized.other, {
                count: formatCount(count),
              })}
              values={{ out: amount(out_cents, 'out'), in: amount(in_cents, 'in') }}
            />
          </p>
          {categoryId !== undefined && (
            <ButtonLink to={movementsOf({ ...scope, categoryId })} variant="secondary" icon="tag">
              {formatCounted(count, copy.seeThese)}
            </ButtonLink>
          )}
        </div>
      )}
      <AccountsBehind behind={summary.accounts_behind} sentences={copy.behind} accounts={accounts} />
      <MissingPurchases payments={summary.older_card_payments} />
    </section>
  );
}

/**
 * One month: the three figures, what is missing, where the money went, by
 * category and by place, what is fixed, and where it came from. Every figure
 * leads to the movements that make it up.
 */
export function MonthReport({
  summary,
  month,
  accountId,
  accounts,
}: {
  /** Undefined while the first one is on its way. */
  summary: Summary | undefined;
  month: string | undefined;
  accountId: string | undefined;
  accounts: readonly Account[];
}) {
  const figuresId = useId();
  const scope: Limits = { from: month, to: month, accountId };
  const figure = (cents: number | undefined, limits: Limits): ReactNode =>
    cents === undefined ? (
      <span className="skeleton" />
    ) : (
      <Link to={movementsOf({ ...scope, ...limits })}>{formatMoney(cents)}</Link>
    );
  const dates = () => {
    const { first_movement_date: from, last_movement_date: to } = summary ?? {};
    return from && to
      ? fillText(from === to ? day : period, { from: formatDate(from), to: formatDate(to) })
      : undefined;
  };
  const totals = (side: 'spending' | 'income', heading: string, empty: string, lines?: readonly CategoryTotal[]) => (
    <Panel heading={heading}>
      <CategoryTotals
        side={side}
        caption={heading}
        captionHidden
        headers={{ category: copy.category, total: copy.total }}
        loading={!lines}
        lines={lines ? categoryLines(lines, scope, side === 'spending' ? 'out' : 'in') : []}
        empty={empty}
      />
    </Panel>
  );
  const fixedShare = summary?.fixed_commitments_share_of_income_basis_points;
  return (
    <>
      <section aria-labelledby={figuresId}>
        <h2 className="visually-hidden" id={figuresId}>
          {month === undefined ? copy.title : fillText(copy.figures, { month: formatMonth(month) })}
        </h2>
        <Figures
          figures={[
            {
              label: copy.balance,
              value: figure(summary?.balance_cents, { countedAs: 'counted' }),
              note: dates(),
              featured: true,
            },
            { label: copy.income, value: figure(summary?.income_cents, { countedAs: 'income' }), direction: 'in' },
            { label: copy.spending, value: figure(summary?.spending_cents, { countedAs: 'spending' }), direction: 'out' },
          ]}
        />
      </section>
      {summary && <ToKnow summary={summary} scope={scope} accounts={accounts} />}
      {totals('spending', copy.spendingByCategory, copy.noSpending, summary?.spending_by_category)}
      <Panel heading={copy.groups.heading}>
        {summary && summary.top_spending_groups.length > 0 && <p className="notes">{copy.groups.onlyOut}</p>}
        <CategoryTotals
          side="spending"
          caption={copy.groups.heading}
          captionHidden
          headers={{ category: copy.groups.group, count: copy.groups.count, total: copy.total }}
          loading={!summary}
          lines={summary ? groupLines(summary.top_spending_groups, scope) : []}
          empty={copy.noSpending}
        />
      </Panel>
      <Panel heading={copy.fixed.heading}>
        <Figures
          figures={[
            {
              label: copy.fixed.total,
              value: figure(summary?.fixed_commitments_cents, { countedAs: 'spending', fixedCommitment: true }),
            },
            {
              label: copy.fixed.other,
              value: figure(summary?.other_spending_cents, { countedAs: 'spending', fixedCommitment: false }),
            },
            {
              label: copy.fixed.share,
              value: summary ? (
                fixedShare === undefined ? (
                  <NoValue />
                ) : (
                  formatShare(fixedShare)
                )
              ) : (
                <span className="skeleton" />
              ),
            },
          ]}
        />
        <CategoryTotals
          side="spending"
          caption={copy.fixed.categories}
          captionHidden
          headers={{ category: copy.category, total: copy.total }}
          loading={!summary}
          lines={
            summary
              ? categoryLines(
                  summary.spending_by_category.filter(({ fixed_commitment }) => fixed_commitment),
                  scope,
                ).map((line) => ({ ...line, share: undefined }))
              : []
          }
          empty={copy.fixed.none}
        />
      </Panel>
      {totals('income', copy.incomeByCategory, copy.noIncome, summary?.income_by_category)}
    </>
  );
}
