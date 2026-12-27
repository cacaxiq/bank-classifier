import { Fragment, type ReactNode } from 'react';
import { Link, useLocation } from 'react-router';
import type { Category } from '../../api/client';
import { FilledText } from '../../components/FilledText';
import { fillText, formatMoney, formatMonth } from '../../format';
import { messages } from '../../messages';
import { evolutionBefore, evolutionOf } from '../evolution/address';
import { groupAt, groupBefore } from '../groups/address';
import { isBehindFigure, reportOf, type Limits } from './address';
import type { ListedPage } from './TransactionsPanel';

const { list: copy } = messages.transactions;
const { within } = copy;

const SEPARATOR = ' · ';

/** The names of what the address only identifies; absent when not known. */
type Names = { category?: string; account?: string; group?: string };

export const monthsOf = ({ from, to }: Limits) => {
  if (from === undefined) {
    return to && fillText(within.until, { to: formatMonth(to) });
  }
  if (to === undefined) {
    return fillText(within.since, { from: formatMonth(from) });
  }
  return from === to ? formatMonth(from) : fillText(within.months, { from: formatMonth(from), to: formatMonth(to) });
};

function countedOf({ countedAs, fixedCommitment, groupId }: Limits): (string | undefined)[] {
  if (countedAs === 'spending' && fixedCommitment !== undefined) {
    return [fixedCommitment ? within.fixed : within.otherSpending];
  }
  return [
    // The movements of a place are what is said; that it is only what counts is for the sum.
    countedAs === 'counted' && groupId !== undefined ? undefined : countedAs && within[countedAs],
    fixedCommitment === undefined ? undefined : fixedCommitment ? within.fixed : within.notFixed,
  ];
}

/** To what a list is limited, piece by piece: "março de 2026", "Supermercado", "Cartão". */
export function wordsOf(limits: Limits, { category, account, group }: Names): ReactNode[] {
  return [
    monthsOf(limits),
    category !== undefined && <bdi>{category}</bdi>,
    ...countedOf(limits),
    limits.groupId === undefined && limits.direction && within[limits.direction],
    group !== undefined && <FilledText text={within.group} values={{ description: <bdi>{group}</bdi> }} />,
    account !== undefined && <bdi>{account}</bdi>,
  ].filter(Boolean);
}

/** The sum in the sense of the figure it is behind: what was spent is positive, as in "Despesas". */
export function totalOf(sum: number, { countedAs, direction }: Limits, kind: Category['kind'] | undefined): number {
  return countedAs === 'spending' || direction === 'out' || kind === 'spending' ? -sum : sum;
}

/** Above a list that does not have every movement: which ones, how much they add up to, and the ways out. */
export function LimitedTo({
  page,
  category,
  accountName,
  everything,
}: {
  page: ListedPage;
  category: Pick<Category, 'name' | 'kind'> | undefined;
  accountName: string | undefined;
  /** The list without the limits. */
  everything: string;
}) {
  const [first] = page.items;
  /** What she was comparing, when she came from there: the way back is to it. */
  const { state } = useLocation();
  const evolution = evolutionBefore(state);
  const group = groupBefore(state);
  // The categories may not have come: every row of the list has the same one.
  const { name, kind } = category ?? { name: first?.category_name, kind: first?.category_kind };
  const ofCategory = page.categoryId === undefined ? undefined : { name, kind };
  const behindFigure = isBehindFigure(page);
  const words = wordsOf(page, {
    category: ofCategory?.name,
    account: page.accountId === undefined ? undefined : (accountName ?? first?.account_name),
    group: page.groupName,
  });
  return (
    <div className="filter">
      <div className="filter__said">
        {behindFigure ? (
          <p className="filter__limits">
            {words.map((word, index) => (
              <Fragment key={index}>
                {index > 0 && SEPARATOR}
                {word}
              </Fragment>
            ))}
          </p>
        ) : (
          ofCategory?.name !== undefined && (
            <p>
              <FilledText text={copy.only} values={{ category: <bdi>{ofCategory.name}</bdi> }} />
            </p>
          )
        )}
        <p className="filter__sum">
          {fillText(copy.sum, { total: formatMoney(totalOf(page.sum_cents, page, ofCategory?.kind)) })}
        </p>
      </div>
      <div className="filter__ways">
        {group && <Link to={groupAt(group.at, group.id)}>{messages.groups.toGroup}</Link>}
        {evolution && <Link to={evolutionOf(evolution)}>{copy.toEvolution}</Link>}
        {page.from !== undefined && page.from === page.to && (
          <Link to={reportOf({ month: page.from, accountId: page.accountId })}>{copy.toReport}</Link>
        )}
        <Link to={everything}>{copy.showAll}</Link>
      </div>
    </div>
  );
}
