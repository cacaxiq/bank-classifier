import type { ComponentProps } from 'react';
import { Link } from 'react-router';
import { Category } from './Category';
import { Table, type Column } from './Table';

export type CategoryTotalLine = {
  id: string;
  name: string;
  /** Absent for what is not a category: a place, by the name the bank gives it. */
  kind?: ComponentProps<typeof Category>['kind'];
  /** Where its movements are. */
  to?: string;
  /** Formatted by `src/format`. */
  total: string;
  /** Of the whole side, formatted; absent when the side has no shares. */
  share?: string;
  /** How many movements, when the table has that column: the number, and its unit for a narrow place. */
  count?: { text: string; unit: string };
  /** From 0 to 1: this total beside the largest one. */
  size: number;
};

/**
 * The smallest total is still seen, and is no longer than it needs to be:
 * beside a very large one, the others still differ. Below zero, no bar.
 */
const barWidth = (size: number) => (size > 0 ? Math.max(0.6, size * 100) : 0);

/**
 * The totals of one side, largest first. The bars compare lengths in one
 * colour: which one each is, and how much, is always written.
 */
export function CategoryTotals({
  caption,
  captionHidden,
  headers,
  lines,
  side,
  loading = false,
  empty,
}: {
  caption: string;
  /** Only when a heading beside the table already says the same. */
  captionHidden?: boolean;
  /** With `count`, the table has a column with the number of movements. */
  headers: { category: string; count?: string; total: string };
  lines: readonly CategoryTotalLine[];
  side: 'spending' | 'income';
  loading?: boolean;
  empty: string;
}) {
  const count: Column<CategoryTotalLine>[] =
    headers.count === undefined
      ? []
      : [
          {
            key: 'count',
            header: headers.count,
            align: 'end',
            cell: ({ count: number }) =>
              number && (
                <>
                  {number.text}
                  <span className="table__unit"> {number.unit}</span>
                </>
              ),
          },
        ];
  return (
    <div className={`totals totals--${side}${headers.count === undefined ? '' : ' totals--places'}`}>
      <Table
        caption={caption}
        captionHidden={captionHidden}
        narrow="keep"
        loading={loading}
        empty={empty}
        rows={lines}
        rowKey={({ id }) => id}
        columns={[
          {
            key: 'category',
            header: headers.category,
            rowHeader: true,
            cell: ({ name, kind, to, share, size }) => (
              <div className="totals__category">
                {kind === undefined ? (
                  <span className="category long-text">
                    {to === undefined ? <bdi>{name}</bdi> : <Link to={to}><bdi>{name}</bdi></Link>}
                  </span>
                ) : (
                  <Category name={name} kind={kind} to={to} />
                )}
                <svg className="totals__track" aria-hidden="true" focusable="false">
                  <rect
                    className={kind === 'uncategorized' ? 'totals__bar totals__bar--open' : 'totals__bar'}
                    width={`${barWidth(size)}%`}
                    height="100%"
                    rx="3"
                  />
                </svg>
                {share !== undefined && <span className="totals__share">{share}</span>}
              </div>
            ),
          },
          ...count,
          {
            key: 'total',
            header: headers.total,
            align: 'end',
            cell: ({ total }) => <span className="totals__total">{total}</span>,
          },
        ]}
      />
    </div>
  );
}
