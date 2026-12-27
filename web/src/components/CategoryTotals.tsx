import type { ComponentProps } from 'react';
import { Category } from './Category';
import { Table } from './Table';

export type CategoryTotalLine = {
  id: string;
  name: string;
  kind: ComponentProps<typeof Category>['kind'];
  /** Where its movements are. */
  to?: string;
  /** Formatted by `src/format`. */
  total: string;
  /** Of the whole side, formatted; absent when the side has no shares. */
  share?: string;
  /** From 0 to 1: this total beside the largest one. */
  size: number;
};

/** The smallest total is still seen; one below zero has no bar. */
const barWidth = (size: number) => (size > 0 ? Math.max(1.5, size * 100) : 0);

/**
 * The totals of one side, largest first. The bars compare lengths in one
 * colour: which category each one is, and how much, is always written.
 */
export function CategoryTotals({
  caption,
  headers,
  lines,
  side,
  loading = false,
  empty,
}: {
  caption: string;
  headers: { category: string; total: string };
  lines: readonly CategoryTotalLine[];
  side: 'spending' | 'income';
  loading?: boolean;
  empty: string;
}) {
  return (
    <div className={`totals totals--${side}`}>
      <Table
        caption={caption}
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
                <Category name={name} kind={kind} to={to} />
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
