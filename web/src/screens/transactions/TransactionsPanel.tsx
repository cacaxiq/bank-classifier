import { useEffect, useRef } from 'react';
import type { TransactionPage } from '../../api/client';
import { Amount } from '../../components/Amount';
import { Category } from '../../components/Category';
import { Failure } from '../../components/Failure';
import { Pages } from '../../components/Pages';
import { Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';

const copy = messages.transactions.list;

/** Every movement, newest first, one page at a time. */
export function TransactionsPanel({
  page,
  limit,
  asking,
  failed,
  onRetry,
  onOffset,
}: {
  /** The last one read; undefined while the first is on its way. */
  page: (TransactionPage & { offset: number }) | undefined;
  limit: number;
  asking: boolean;
  /** Another page, or a newer reading, did not arrive: the rows stay. */
  failed: boolean;
  onRetry: () => void;
  onOffset: (offset: number) => void;
}) {
  const heading = useRef<HTMLHeadingElement>(null);
  const offset = page?.offset;
  const shown = useRef(offset);

  // Another page is read from its beginning, once it is there.
  useEffect(() => {
    const turned = shown.current !== undefined && shown.current !== offset;
    shown.current = offset;
    if (turned) {
      heading.current?.focus({ preventScroll: true });
      heading.current?.closest('section')?.scrollIntoView?.({ block: 'start' });
    }
  }, [offset]);

  return (
    <Panel
      heading={copy.heading}
      headingRef={heading}
      actions={page && <p className="note">{formatCounted(page.total_count, copy.count)}</p>}
    >
      <Table
        caption={copy.heading}
        captionHidden
        narrow="brief"
        rows={page?.items ?? []}
        loading={!page}
        refreshing={asking && page !== undefined}
        rowKey={({ id }) => id}
        columns={[
          {
            key: 'date',
            header: copy.date,
            align: 'fit',
            cell: ({ movement_date }) => formatDate(movement_date),
          },
          {
            key: 'description',
            header: copy.description,
            rowHeader: true,
            cell: ({ description }) => <bdi>{description}</bdi>,
          },
          {
            key: 'amount',
            header: copy.amount,
            align: 'end',
            cell: ({ amount_cents, direction }) => (
              <Amount text={formatMoney(amount_cents)} direction={direction} />
            ),
          },
          {
            key: 'category',
            header: copy.category,
            align: 'label',
            cell: ({ category_name, category_kind }) => (
              <Category name={category_name} kind={category_kind} />
            ),
          },
        ]}
      />
      {page && failed && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            heading.current?.focus();
            onRetry();
          }}
        />
      )}
      {page && (
        <Pages offset={page.offset} limit={limit} total={page.total_count} onChange={onOffset} />
      )}
    </Panel>
  );
}
