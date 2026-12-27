import { useState } from 'react';
import {
  previewStatement,
  type Account,
  type ColumnMapping,
  type ImportPreview,
  type ImportResult,
  type Statement,
} from '../../api/client';
import { Button } from '../../components/Button';
import { Message } from '../../components/Message';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { MoneyInWarning, NothingReadable, NowInSight, OtherAccountNote, useOneAtATime } from './Confirmation';
import { LeftOut, OtherSheets } from './LeftOut';
import { ReadingTable } from './ReadingTable';
import { Step } from './Step';
import { useImport } from './useImport';

const { columns, remembered: copy, row } = messages.import;

/**
 * In place of the columns when the account remembers them: which mapping is
 * used, how the first rows are read with it, and one button.
 */
export function RememberedStep({
  statement,
  account,
  preview,
  mapping,
  onRemap,
  onImporting,
  onImported,
}: {
  statement: Statement;
  /** The one the file is for. */
  account: Pick<Account, 'name'>;
  preview: ImportPreview;
  /** The remembered one, with the header where this file has it. */
  mapping: ColumnMapping;
  onRemap: (importConfirmed: string | undefined) => void;
  onImporting: (importing: boolean) => void;
  onImported: (result: ImportResult) => void;
}) {
  const [{ mostly_money_in: mostlyMoneyIn = false, found_in_other_account: found }, setLatest] = useState(preview);
  const { importing, refused, confirmed, answerTo, submit } = useImport({
    statement,
    found,
    onImporting,
    onImported,
    onUnconfirmed: async (what) =>
      what === 'moneyIn'
        ? setLatest((last) => ({ ...last, mostly_money_in: true }))
        : setLatest(await previewStatement(statement, mapping)),
  });
  const { held, opened } = useOneAtATime(preview.found_in_other_account, confirmed.otherAccount);
  const unconfirmed = [
    mostlyMoneyIn && !held && !confirmed.moneyIn,
    found?.confirmation_required && !confirmed.otherAccount,
  ].filter(Boolean).length;
  const twoColumns = mapping.amount_mode === 'debit_credit';
  const rows = preview.interpreted_rows ?? [];
  const unreadable = preview.readable_row_count === 0;
  const leftOut = unreadable ? 0 : (preview.rejected_row_count ?? 0);
  const rest = (
    <>
      {unreadable && <NothingReadable rows={rows} />}
      <OtherSheets sheet={preview.sheet} />
      <dl className="mapping">
        <Fact name={copy.headerRow} value={String(mapping.header_row)} />
        <Fact name={row.date} value={mapping.date_column} />
        <Fact name={row.description} value={mapping.description_column} />
        {twoColumns ? (
          <>
            <Fact name={row.debit} value={mapping.debit_column ?? ''} />
            <Fact name={row.credit} value={mapping.credit_column ?? ''} />
          </>
        ) : (
          <>
            <Fact name={row.amount} value={mapping.amount_column ?? ''} />
            <div className="mapping__sign">
              <dt>{copy.sign}</dt>
              <dd>{mapping.positive_is_spending ? copy.positive : copy.negative}</dd>
            </div>
          </>
        )}
      </dl>
      {preview.ignored_line_count > 0 && (
        <p className="note">
          {formatCounted(preview.ignored_line_count, columns.ignored, { row: String(mapping.header_row) })}
        </p>
      )}
      <ReadingTable rows={rows} />
      {leftOut > 0 && <LeftOut preview={preview} />}
      {mostlyMoneyIn && (
        <MoneyInWarning sign={twoColumns ? 'columnsRemembered' : 'remembered'} {...answerTo('moneyIn', false)} />
      )}
    </>
  );
  return (
    <Step heading={copy.heading}>
      {found && <OtherAccountNote found={found} chosen={account.name} answer={answerTo('otherAccount', false)} />}
      <NowInSight shown={opened} />
      {!held && rest}
      {refused && (
        <Message kind="danger">
          <p>{refused}</p>
        </Message>
      )}
      <div className="step__actions">
        {/* The mapping she sees is the one that is sent: another window can have changed the remembered one. */}
        <Button
          variant="primary"
          icon="upload"
          busy={importing}
          busyLabel={columns.submitting}
          disabled={unreadable || unconfirmed > 0}
          onClick={() => void submit(mapping)}
        >
          {columns.submit}
        </Button>
        {!held && (
          <Button disabled={importing} onClick={() => onRemap(confirmed.otherAccount ? found?.import_id : undefined)}>
            {copy.remap}
          </Button>
        )}
        {(unconfirmed > 0 || (leftOut > 0 && !held)) && (
          <p className="note">
            {unconfirmed > 0 ? formatCounted(unconfirmed, columns.pending) : formatCounted(leftOut, columns.willBeLeftOut)}
          </p>
        )}
      </div>
    </Step>
  );
}

/** A name of the file, as the bank writes it. */
const Fact = ({ name, value }: { name: string; value: string }) => (
  <div>
    <dt>{name}</dt>
    <dd>
      <bdi>{value}</bdi>
    </dd>
  </div>
);
