import type { ReactNode, Ref } from 'react';
import type { Import, ImportPage } from '../../api/client';
import { Button, ButtonLink } from '../../components/Button';
import { Pages } from '../../components/Pages';
import { EmptyState, Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { fillText, formatCount, formatCounted, formatDateTime } from '../../format';
import { messages } from '../../messages';

const copy = messages.history;

/** The files imported, the newest first, one page at a time. */
export function ImportsPanel({
  page,
  limit,
  refreshing = false,
  headingRef,
  listRef,
  notice,
  onDelete,
  onOffset,
}: {
  /** The last one read; undefined while the first is on its way. */
  page: (ImportPage & { offset: number }) | undefined;
  limit: number;
  refreshing?: boolean;
  headingRef?: Ref<HTMLHeadingElement>;
  listRef?: Ref<HTMLDivElement>;
  /** About what she has just done: stays in sight while she goes on. */
  notice?: ReactNode;
  onDelete: (row: Import) => void;
  onOffset: (offset: number) => void;
}) {
  const number = (key: 'added' | 'skipped' | 'rejected') => ({
    key,
    header: copy[key],
    hint: copy[`${key}Hint`],
    align: 'end' as const,
    cell: (row: Import) => formatCount(row[`${key}_count`]),
  });
  return (
    <Panel
      heading={copy.heading}
      headingRef={headingRef}
      actions={page && page.total_count > 0 && <p className="note">{formatCounted(page.total_count, copy.count)}</p>}
    >
      {notice && <div className="notice">{notice}</div>}
      {page?.total_count === 0 ? (
        <EmptyState
          action={
            <ButtonLink to="/importar" icon="upload">
              {copy.import}
            </ButtonLink>
          }
        >
          {copy.empty}
        </EmptyState>
      ) : (
        <div className="imports" ref={listRef}>
          <Table
            caption={copy.heading}
            captionHidden
            rows={page?.items ?? []}
            loading={!page}
            refreshing={refreshing && page !== undefined}
            rowKey={({ id }) => id}
            columns={[
              { key: 'when', header: copy.when, align: 'fit', cell: ({ imported_at }) => formatDateTime(imported_at) },
              { key: 'file', header: copy.file, rowHeader: true, cell: ({ file_name }) => <bdi>{file_name}</bdi> },
              {
                key: 'account',
                header: copy.account,
                align: 'label',
                cell: ({ account_name }) => <bdi className="long-text">{account_name}</bdi>,
              },
              number('added'),
              number('skipped'),
              number('rejected'),
              {
                key: 'actions',
                header: copy.actions,
                headerHidden: true,
                align: 'actions',
                cell: (row) => (
                  <div className="row-actions">
                    <Button
                      variant="quiet"
                      data-import={row.id}
                      aria-label={fillText(copy.deleteOf, {
                        file: row.file_name,
                        when: formatDateTime(row.imported_at),
                      })}
                      onClick={() => onDelete(row)}
                    >
                      {copy.delete}
                    </Button>
                  </div>
                ),
              },
            ]}
          />
        </div>
      )}
      {page && <Pages offset={page.offset} limit={limit} total={page.total_count} onChange={onOffset} />}
    </Panel>
  );
}
