import { Fragment, useState } from 'react';
import type { ImportResult, RejectedRow } from '../../api/client';
import { Button, ButtonLink } from '../../components/Button';
import { Message } from '../../components/Message';
import { Table } from '../../components/Table';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { NotRemembered } from './Confirmation';
import { Step } from './Step';

const { result: copy, reasons } = messages.import;

/** A file can have thousands of rows that are not movements. */
const FIRST_ROWS = 100;

const BETWEEN_CELLS = ' · ';

export function ResultStep({ result, onAgain }: { result: ImportResult; onAgain: () => void }) {
  const { import: stored, rejected_rows: rejected } = result;
  return (
    <Step heading={copy.heading}>
      <Message
        kind={stored.added_count > 0 ? 'success' : 'info'}
        title={stored.added_count > 0 ? formatCounted(stored.added_count, copy.imported) : copy.nothingNew}
      >
        <p>
          {copy.account} <bdi>{`«${stored.account_name}»`}</bdi>
          {BETWEEN_CELLS}
          {copy.file} <bdi>{`«${stored.file_name}»`}</bdi>
        </p>
        {stored.skipped_count > 0 && <p>{formatCounted(stored.skipped_count, copy.skipped)}</p>}
      </Message>
      {result.mapping_not_remembered && <NotRemembered reason={result.mapping_not_remembered} />}
      {rejected.length > 0 && <RejectedTable rows={rejected} />}
      <div className="step__actions">
        <ButtonLink to="/movimentos">{copy.transactions}</ButtonLink>
        <Button onClick={onAgain}>{copy.again}</Button>
      </div>
    </Step>
  );
}

function RejectedTable({ rows }: { rows: readonly RejectedRow[] }) {
  const [all, setAll] = useState(rows.length <= FIRST_ROWS);
  return (
    <>
      <Table
        caption={formatCounted(rows.length, copy.leftOut)}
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
