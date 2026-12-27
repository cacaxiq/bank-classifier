import { Fragment, type ReactNode } from 'react';
import { Link } from 'react-router';
import type { Account, Category, Evolution, Summary } from '../../api/client';
import { ButtonLink } from '../../components/Button';
import { MissingPurchases } from '../../components/MissingPurchases';
import { MonthColumns } from '../../components/MonthColumns';
import { NoValue } from '../../components/NoValue';
import { Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { fillText, formatCounted, formatDate, formatMoney, formatMonth } from '../../format';
import { messages } from '../../messages';
import { AccountsBehind } from '../AccountsBehind';
import { movementsOf, reportOf, type Limits } from '../transactions/address';
import { cameFromEvolution } from './address';
import { cardsBeginning, cutEnds, partialMonths } from './partial';
import { formatDifference, formatVariation } from './range';

const copy = messages.evolution;
type Point = Evolution['points'][number];

/** `de abril de 2025 a março de 2026`, or `em março de 2026`. */
export function rangeText(points: readonly Point[]): string {
  const [from, to] = [formatMonth(points[0]!.month), formatMonth(points.at(-1)!.month)];
  return fillText(points.length === 1 ? copy.oneMonth : copy.range, { from, to });
}

const valueOf = (cents: number) => ({ cents, text: formatMoney(cents) });

/** Movements still without a category, on the side of the category followed: some of them can be its own. */
export type Uncategorized = { categoryId: string; count: number; cents: number };

/** What of this side has no category yet. */
export function uncategorizedOf(summary: Summary, side: 'spending' | 'income'): Uncategorized | undefined {
  const line = (side === 'income' ? summary.income_by_category : summary.spending_by_category).find(
    ({ category_kind }) => category_kind === 'uncategorized',
  );
  return line && { categoryId: line.category_id, count: line.transaction_count, cents: line.total_cents };
}

/**
 * The months compared, each chart with its table right under it. The category
 * followed comes first, when there is one.
 */
export function EvolutionPanels({
  evolution,
  category,
  uncategorized,
  accountId,
  withData,
  accounts,
}: {
  /** Of one month at least. */
  evolution: Evolution;
  category: Pick<Category, 'id' | 'name' | 'kind'> | undefined;
  uncategorized: Uncategorized | undefined;
  accountId: string | undefined;
  /** Every month with data, the newest first. */
  withData: readonly string[];
  accounts: readonly Account[];
}) {
  const { points } = evolution;
  const range = rangeText(points);
  const newestFirst = [...points].reverse();
  // One account alone has only its own ends.
  const cards = accountId === undefined ? accounts.filter(({ type }) => type === 'credit_card') : [];
  const beginnings = cardsBeginning(evolution, cards);
  const partialOf = partialMonths(evolution, cutEnds(evolution, withData), cards);
  /** Without the purchases of a card, what was spent can be higher; what came in is whole. */
  const spendingIsPartial = (month: string) => partialOf(month).everything || partialOf(month).purchases;
  // Before a card its purchases are not here: the lower months were not cheaper.
  const since =
    beginnings.length === 0
      ? undefined
      : {
          months: beginnings.map((day) => day.slice(0, 7)),
          label:
            beginnings.length === 1 ? fillText(copy.cardSince, { date: formatDate(beginnings[0]!) }) : copy.cardsSince,
        };
  const followsIncome = category?.kind === 'income';
  const followed: Limits = { from: points[0]!.month, to: points.at(-1)!.month, accountId, categoryId: category?.id };
  /** The month, and what has to be known of it before comparing. */
  const monthCell = (name: ReactNode, note: string | undefined) => (
    <>
      {name}
      {note && <span className="evolution__note"> {note}</span>}
    </>
  );
  const ofCategory = (month: string) => {
    const { everything, note, noteOfIncome } = partialOf(month);
    return followsIncome
      ? { note: noteOfIncome, partial: everything }
      : { note, partial: spendingIsPartial(month) };
  };
  // Said once, in the panel that comes first.
  const behind = evolution.accounts_behind.filter(
    ({ account_type }) => !followsIncome || account_type === 'checking',
  );
  const stopped = behind.length > 0 && (
    <AccountsBehind behind={behind} sentences={copy.behind} accounts={accounts} />
  );
  const card = evolution.older_card_payments && <MissingPurchases payments={evolution.older_card_payments} />;
  // With an account that stopped, the older bills wait for the panel of all
  // the months: the chart of the category is not pushed further down.
  const cardWithCategory = category !== undefined && !followsIncome && behind.length === 0;
  const notes = (...all: ReactNode[]) =>
    all.some(Boolean) && (
      <div className="notes evolution__missing">
        {all.map((one, index) => (
          <Fragment key={index}>{one}</Fragment>
        ))}
      </div>
    );
  const chart = (columns: ReactNode) => (points.length < 2 ? <p className="notes">{copy.tooFew}</p> : columns);
  return (
    <>
      {category && (
        <Panel heading={category.name}>
          {uncategorized && (
            <div className="notes notes__action evolution__uncategorized">
              <p>
                {formatCounted(uncategorized.count, copy.uncategorized, {
                  total: formatMoney(uncategorized.cents),
                  category: category.name,
                })}
              </p>
              <ButtonLink
                to={movementsOf({
                  ...followed,
                  categoryId: uncategorized.categoryId,
                  direction: followsIncome ? 'in' : 'out',
                })}
                state={cameFromEvolution(followed)}
                variant="secondary"
                icon="tag"
              >
                {formatCounted(uncategorized.count, copy.seeUncategorized)}
              </ButtonLink>
            </div>
          )}
          {notes(stopped, cardWithCategory && card)}
          {chart(
            <MonthColumns
              label={fillText(copy.categoryImage, { category: category.name, range })}
              columns={[{ label: copy.total, mark: followsIncome ? 'in' : 'out' }]}
              since={followsIncome ? undefined : since}
              partial={copy.partial.mark}
              months={points.map(({ month, category_total_cents: total = 0 }) => ({
                month,
                name: formatMonth(month),
                note: ofCategory(month).note,
                values: [{ ...valueOf(total), partial: ofCategory(month).partial }],
              }))}
            />,
          )}
          <Table
            caption={fillText(copy.categoryTable, { category: category.name })}
            captionHidden
            rows={newestFirst}
            rowKey={({ month }) => month}
            columns={[
              {
                key: 'month',
                header: copy.month,
                rowHeader: true,
                cell: ({ month }) => monthCell(formatMonth(month), ofCategory(month).note),
              },
              {
                key: 'total',
                header: copy.total,
                align: 'end',
                cell: ({ month, category_total_cents: total = 0 }) => (
                  <Link
                    to={movementsOf({ categoryId: category.id, from: month, to: month, accountId })}
                    state={cameFromEvolution(followed)}
                  >
                    {formatMoney(total)}
                  </Link>
                ),
              },
              {
                key: 'change',
                header: copy.change,
                align: 'end',
                cell: ({ category_change_cents: change }) =>
                  change === undefined ? <NoValue /> : formatDifference(change),
              },
              {
                key: 'share',
                header: copy.changeShare,
                align: 'end',
                cell: ({ category_change_basis_points: change }) =>
                  change === undefined ? <NoValue /> : formatVariation(change),
              },
            ]}
          />
        </Panel>
      )}
      <Panel heading={copy.months}>
        {notes(!category && stopped, !cardWithCategory && card)}
        {chart(
          <MonthColumns
            label={fillText(copy.monthsImage, { range })}
            columns={[
              { label: copy.income, mark: 'in' },
              { label: copy.spending, mark: 'out' },
            ]}
            difference={copy.balance}
            since={since}
            partial={copy.partial.mark}
            months={points.map(({ month, income_cents, spending_cents, balance_cents }) => ({
              month,
              name: formatMonth(month),
              note: partialOf(month).note,
              values: [
                { ...valueOf(income_cents), partial: partialOf(month).everything },
                { ...valueOf(spending_cents), partial: spendingIsPartial(month) },
              ],
              difference: { ...valueOf(balance_cents), partial: spendingIsPartial(month) },
            }))}
          />,
        )}
        <Table
          caption={copy.months}
          captionHidden
          rows={newestFirst}
          rowKey={({ month }) => month}
          columns={[
            {
              key: 'month',
              header: copy.month,
              rowHeader: true,
              cell: ({ month }) =>
                monthCell(<Link to={reportOf({ month, accountId })}>{formatMonth(month)}</Link>, partialOf(month).note),
            },
            { key: 'income', header: copy.income, align: 'end', cell: ({ income_cents }) => formatMoney(income_cents) },
            {
              key: 'spending',
              header: copy.spending,
              align: 'end',
              cell: ({ spending_cents }) => formatMoney(spending_cents),
            },
            {
              key: 'balance',
              header: copy.balance,
              align: 'end',
              cell: ({ balance_cents }) => <strong>{formatMoney(balance_cents)}</strong>,
            },
          ]}
        />
      </Panel>
    </>
  );
}
