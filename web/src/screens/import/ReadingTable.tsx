import type { InterpretedRow } from '../../api/client';
import { Amount } from '../../components/Amount';
import { Table } from '../../components/Table';
import { fillText, formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';

const { columns: copy, row: rowCopy, reasons } = messages.import;

/**
 * The first rows as movements, or why one will be left out. How many go out
 * and how many come in is said in words too, and announced when it changes:
 * a file read with the wrong sign is noticed here.
 */
export function ReadingTable({ rows, asking = false }: { rows: readonly InterpretedRow[]; asking?: boolean }) {
  const [out, into] = (['out', 'in'] as const).map(
    (side) => rows.filter(({ direction }) => direction === side).length,
  ) as [number, number];
  return (
    <div className="reading">
      <Table
        caption={copy.reading}
        rows={rows}
        loading={asking && rows.length === 0}
        refreshing={asking && rows.length > 0}
        rowKey={({ row_number }) => row_number}
        rowNote={({ row_number, reject_reason }) =>
          reject_reason &&
          fillText(copy.leftOut, {
            row: String(row_number),
            reason: reasons[reject_reason],
          })
        }
        columns={[
          {
            key: 'date',
            header: rowCopy.date,
            align: 'fit',
            cell: ({ movement_date }) => movement_date && formatDate(movement_date),
          },
          {
            key: 'description',
            header: rowCopy.description,
            rowHeader: true,
            cell: ({ description }) => <bdi>{description}</bdi>,
          },
          {
            key: 'amount',
            header: rowCopy.amount,
            align: 'end',
            cell: ({ amount_cents, direction }) =>
              amount_cents !== undefined &&
              direction && <Amount text={formatMoney(amount_cents)} direction={direction} named />,
          },
        ]}
      />
      <p className="reading__sides" role="status">
        {!asking &&
          out + into > 0 &&
          fillText(copy.sides, { out: formatCounted(out, copy.out), in: formatCounted(into, copy.in) })}
      </p>
    </div>
  );
}
