import type { Ref } from 'react';
import type { Transaction, TransactionPage } from '../../api/client';
import { Amount } from '../../components/Amount';
import { Category } from '../../components/Category';
import { Pages } from '../../components/Pages';
import { Panel } from '../../components/Panel';
import { Table, type Column } from '../../components/Table';
import { formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';

const copy = messages.groups.detail;

/** The movements of a group, the newest first, one page at a time. */
export function GroupMovements({
  page,
  limit,
  mixed,
  refreshing,
  headingRef,
  onOffset,
}: {
  /** The last one read; undefined while the first is on its way. */
  page: (TransactionPage & { offset: number }) | undefined;
  limit: number;
  /** They are in more than one category: each one says its own. */
  mixed: boolean;
  refreshing: boolean;
  headingRef: Ref<HTMLHeadingElement>;
  onOffset: (offset: number) => void;
}) {
  const category: Column<Transaction>[] = mixed
    ? [
        {
          key: 'category',
          header: copy.category,
          cell: ({ category_name, category_kind }) => <Category name={category_name} kind={category_kind} />,
        },
      ]
    : [];
  return (
    <Panel
      heading={copy.heading}
      headingRef={headingRef}
      actions={page && <p className="note">{formatCounted(page.total_count, copy.count)}</p>}
    >
      <div className={mixed ? 'movements movements--mixed' : 'movements'}>
        <Table
          caption={copy.heading}
          captionHidden
          narrow="brief"
          rows={page?.items ?? []}
          loading={!page}
          refreshing={refreshing && page !== undefined}
          rowKey={({ id }) => id}
          columns={[
            { key: 'date', header: copy.date, align: 'fit', cell: ({ movement_date }) => formatDate(movement_date) },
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
              cell: ({ amount_cents, direction }) => <Amount text={formatMoney(amount_cents)} direction={direction} />,
            },
            {
              key: 'account',
              header: copy.account,
              align: 'label',
              cell: ({ account_name }) => <bdi className="movements__account">{account_name}</bdi>,
            },
            ...category,
          ]}
        />
      </div>
      {page && <Pages offset={page.offset} limit={limit} total={page.total_count} onChange={onOffset} />}
    </Panel>
  );
}
