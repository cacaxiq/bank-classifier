/* The roles are written out because a table laid out as blocks (narrow
   places) loses them in some browsers. */
/* eslint-disable jsx-a11y/no-redundant-roles, jsx-a11y/no-noninteractive-tabindex,
   jsx-a11y/no-interactive-element-to-noninteractive-role */
import { useId, type ReactNode } from 'react';
import { messages } from '../messages';
import { Icon } from './Icon';

export type Column<Row> = {
  key: string;
  header: string;
  /** Only for a column of buttons, whose names say what they do. */
  headerHidden?: boolean;
  /** What the header means, under it. */
  hint?: string;
  cell: (row: Row) => ReactNode;
  /** `end`: amounts and counts, aligned on the right. `fit`: dates. `label`: a short name. `control`: a field. `direction`: one short word. `actions`: the buttons of the row. */
  align?: 'start' | 'end' | 'fit' | 'label' | 'control' | 'direction' | 'actions';
  /** The column that names the row, read with each of its cells. */
  rowHeader?: boolean;
  /** What the column is used for: marks the whole column. */
  tag?: string;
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
  refreshing = false,
  rowNote,
  empty,
}: {
  caption: string;
  /** Only when a heading beside the table already says the same. */
  captionHidden?: boolean;
  columns: readonly Column<Row>[];
  rows: readonly Row[];
  rowKey: (row: Row) => string | number;
  /**
   * `stack` turns rows into blocks of label and value; `brief` into blocks
   * without labels, for values that explain themselves: date and amount, then
   * the row header, then the rest. `keep` changes nothing, for two short
   * columns; `scroll` keeps the grid of a raw file.
   */
  narrow?: 'stack' | 'brief' | 'keep' | 'scroll';
  loading?: boolean;
  /** The rows shown are about to be replaced. */
  refreshing?: boolean;
  /** For a row without values: what is said in place of its cells. */
  rowNote?: (row: Row) => ReactNode;
  empty?: string;
}) {
  const captionId = useId();
  const className = ({ align, tag }: Column<Row>) =>
    [
      align !== undefined &&
        align !== 'start' && `table__cell--${align}`,
      tag !== undefined && 'table__cell--tagged',
    ]
      .filter(Boolean)
      .join(' ') || undefined;

  const cells = (row: Row) =>
    columns.map((column) =>
      column.rowHeader ? (
        <th key={column.key} role="rowheader" scope="row" className={className(column)}>
          {column.cell(row)}
        </th>
      ) : (
        <td key={column.key} role="cell" data-label={column.header} className={className(column)}>
          {column.cell(row)}
        </td>
      ),
    );

  const table = (
    <table role="table" aria-busy={loading || refreshing || undefined}>
      <caption id={captionId} className={captionHidden ? 'visually-hidden' : undefined}>
        {caption}
        {(loading || refreshing) && <span className="visually-hidden"> {messages.table.loading}</span>}
      </caption>
      <thead role="rowgroup">
        <tr role="row">
          {columns.map((column) => (
            <th key={column.key} role="columnheader" scope="col" className={className(column)}>
              {column.tag !== undefined && (
                <>
                  <span className="table__tag">{column.tag}</span>{' '}
                </>
              )}
              <bdi className={column.headerHidden ? 'visually-hidden' : undefined}>{column.header}</bdi>
              {column.hint && (
                <>
                  {' '}
                  <span className="table__hint">{column.hint}</span>
                </>
              )}
            </th>
          ))}
        </tr>
      </thead>
      <tbody role="rowgroup">
        {loading &&
          SKELETON_ROWS.map((row) => (
            <tr key={row} aria-hidden="true">
              {columns.map((column) => (
                <td key={column.key} className={className(column)}>
                  <span className="skeleton" />
                </td>
              ))}
            </tr>
          ))}
        {!loading &&
          rows.map((row) => {
            const note = rowNote?.(row);
            return (
              <tr key={rowKey(row)} role="row">
                {note ? (
                  <td role="cell" colSpan={columns.length} className="table__note">
                    <div>
                      <Icon name="warning" />
                      <span>{note}</span>
                    </div>
                  </td>
                ) : (
                  cells(row)
                )}
              </tr>
            );
          })}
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
    <div className={`table table--${narrow}${refreshing ? ' table--refreshing' : ''}`}>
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
