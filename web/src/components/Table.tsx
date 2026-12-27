/* The roles are written out because a table laid out as blocks (narrow
   places) loses them in some browsers. */
/* eslint-disable jsx-a11y/no-redundant-roles, jsx-a11y/no-noninteractive-tabindex,
   jsx-a11y/no-interactive-element-to-noninteractive-role */
import { useId, type ReactNode } from 'react';
import { messages } from '../messages';

export type Column<Row> = {
  key: string;
  header: string;
  cell: (row: Row) => ReactNode;
  /** `end`: amounts and counts, aligned on the right. `fit`: dates. */
  align?: 'start' | 'end' | 'fit';
  /** The column that names the row, read with each of its cells. */
  rowHeader?: boolean;
};

const SKELETON_ROWS = [0, 1, 2, 3, 4];

export function Table<Row>({
  caption,
  captionHidden = false,
  columns,
  rows,
  rowKey,
  narrow = 'stack',
  loading = false,
  empty,
}: {
  caption: string;
  /** Only when a heading beside the table already says the same. */
  captionHidden?: boolean;
  columns: readonly Column<Row>[];
  rows: readonly Row[];
  rowKey: (row: Row) => string | number;
  /** `stack` turns rows into blocks; `scroll` keeps the grid of a raw file. */
  narrow?: 'stack' | 'scroll';
  loading?: boolean;
  empty?: string;
}) {
  const captionId = useId();
  const className = (align: Column<Row>['align']) =>
    align === 'end' || align === 'fit' ? `table__cell--${align}` : undefined;

  const table = (
    <table role="table" aria-busy={loading || undefined}>
      <caption id={captionId} className={captionHidden ? 'visually-hidden' : undefined}>
        {caption}
        {loading && <span className="visually-hidden"> {messages.table.loading}</span>}
      </caption>
      <thead role="rowgroup">
        <tr role="row">
          {columns.map(({ key, header, align }) => (
            <th key={key} role="columnheader" scope="col" className={className(align)}>
              {header}
            </th>
          ))}
        </tr>
      </thead>
      <tbody role="rowgroup">
        {loading &&
          SKELETON_ROWS.map((row) => (
            <tr key={row} aria-hidden="true">
              {columns.map(({ key, align }) => (
                <td key={key} className={className(align)}>
                  <span className="skeleton" />
                </td>
              ))}
            </tr>
          ))}
        {!loading &&
          rows.map((row) => (
            <tr key={rowKey(row)} role="row">
              {columns.map(({ key, header, cell, align, rowHeader }) =>
                rowHeader ? (
                  <th key={key} role="rowheader" scope="row" className={className(align)}>
                    {cell(row)}
                  </th>
                ) : (
                  <td key={key} role="cell" data-label={header} className={className(align)}>
                    {cell(row)}
                  </td>
                ),
              )}
            </tr>
          ))}
        {!loading && rows.length === 0 && (
          <tr role="row">
            <td role="cell" colSpan={columns.length} className="table__empty">
              {empty ?? messages.table.empty}
            </td>
          </tr>
        )}
      </tbody>
    </table>
  );

  return (
    <div className={`table table--${narrow}`}>
      {narrow === 'scroll' ? (
        <div className="table__scroll" role="region" aria-labelledby={captionId} tabIndex={0}>
          {table}
        </div>
      ) : (
        table
      )}
    </div>
  );
}
