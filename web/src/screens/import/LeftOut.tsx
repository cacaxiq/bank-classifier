import { Fragment, useState } from 'react';
import type { ImportPreview, RejectedRow } from '../../api/client';
import { Button } from '../../components/Button';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { Table } from '../../components/Table';
import { fillText, formatCount, formatCounted } from '../../format';
import { messages } from '../../messages';

const { result: copy, reasons } = messages.import;
const { willBeLeftOut, sheets } = messages.import.columns;

/** A file can have thousands of rows that are not movements. */
const FIRST_ROWS = 100;
const BETWEEN_CELLS = ' · ';

/**
 * Before importing: how many rows of the whole file stay out, wherever they
 * are, and behind one press which ones and why. Nothing when all are read.
 */
export function LeftOut({ preview }: { preview: ImportPreview }) {
  const { rejected_row_count: count = 0, rejected_rows: rows = [] } = preview;
  if (count === 0) {
    return null;
  }
  return (
    <div className="left-out">
      <Message kind="warning" title={formatCounted(count, willBeLeftOut)} />
      <details>
        <summary>{willBeLeftOut.see}</summary>
        {rows.length < count && <p className="note">{fillText(willBeLeftOut.first, { count: formatCount(rows.length) })}</p>}
        <RejectedTable caption={willBeLeftOut.caption} rows={rows} />
      </details>
    </div>
  );
}

/** Only one sheet of a workbook is read: which, and how to import the others. Nothing when there is no other. */
export function OtherSheets({ sheet }: { sheet: ImportPreview['sheet'] }) {
  if (!sheet || sheet.unread_count === 0) {
    return null;
  }
  return (
    <Message kind="warning" title={<FilledText text={sheets.title} values={{ sheet: <bdi>{sheet.name}</bdi> }} />}>
      <p>{formatCounted(sheet.unread_count, sheets.unread)}</p>
      <p>{formatCounted(sheet.unread_count, sheets.wayOut)}</p>
    </Message>
  );
}

/** The rows that are not movements: their number, why, and what they have. */
export function RejectedTable({ caption, rows }: { caption: string; rows: readonly RejectedRow[] }) {
  const [all, setAll] = useState(rows.length <= FIRST_ROWS);
  return (
    <>
      <Table
        caption={caption}
        rows={all ? rows : rows.slice(0, FIRST_ROWS)}
        rowKey={({ row_number }) => row_number}
        columns={[
          { key: 'row', header: copy.row, align: 'fit', cell: ({ row_number }) => row_number },
          { key: 'reason', header: copy.reason, align: 'fit', rowHeader: true, cell: ({ reason }) => reasons[reason] },
          { key: 'content', header: copy.content, cell: ({ cells }) => <Cells cells={cells} /> },
        ]}
      />
      {!all && (
        <div>
          <Button onClick={() => setAll(true)}>{copy.showAll}</Button>
        </div>
      )}
    </>
  );
}

/** What the row has, in the order of the file; its empty cells say nothing. */
function Cells({ cells }: { cells: readonly string[] }) {
  return (
    <span className="long-text">
      {cells
        .filter((cell) => cell !== '')
        .map((cell, index) => (
          <Fragment key={index}>
            {index > 0 && BETWEEN_CELLS}
            <bdi>{cell}</bdi>
          </Fragment>
        ))}
    </span>
  );
}
