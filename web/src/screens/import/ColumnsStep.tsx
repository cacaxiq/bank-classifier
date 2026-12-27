import { useId, useRef, useState, type Ref } from 'react';
import { flushSync } from 'react-dom';
import {
  ApiFailure,
  importStatement,
  previewStatement,
  type ColumnMapping,
  type ImportPreview,
  type ImportResult,
  type InterpretedRow,
  type Statement,
} from '../../api/client';
import { Amount } from '../../components/Amount';
import { Button } from '../../components/Button';
import { CheckboxField, SelectField } from '../../components/Field';
import { Message } from '../../components/Message';
import { useFocusMain } from '../../components/Shell';
import { Table, type Column } from '../../components/Table';
import { fillText, formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';
import { importProblem } from './problems';
import { Step } from './Step';

const { columns: copy, row: rowCopy, reasons, problems } = messages.import;

const ROLES = ['date', 'description', 'amount'] as const;
type Role = (typeof ROLES)[number];
/** The column chosen for each role; empty while none is. */
type Choice = Readonly<Record<Role, string>>;

/** The reading of the current choice, or why there is none to show. */
type Reading =
  | { state: 'none' }
  | { state: 'shown' | 'asking'; rows: readonly InterpretedRow[]; mostlyMoneyIn: boolean }
  | { state: 'failed'; problem: string };

function proposedChoice(mapping: ColumnMapping | undefined): Choice {
  return {
    date: mapping?.date_column ?? '',
    description: mapping?.description_column ?? '',
    amount: mapping?.amount_column ?? '',
  };
}

const shownReading = ({ interpreted_rows, mostly_money_in }: ImportPreview): Reading => ({
  state: 'shown',
  rows: interpreted_rows ?? [],
  mostlyMoneyIn: mostly_money_in ?? false,
});

const isComplete = (choice: Choice) => ROLES.every((role) => choice[role] !== '');

/** The role to correct when a column has two: the last one changed, if it can. */
function repeatedRole(choice: Choice, changed: Role | undefined): Role | undefined {
  const repeated = ROLES.filter(
    (role) => choice[role] !== '' && ROLES.some((other) => other !== role && choice[other] === choice[role]),
  );
  return repeated.find((role) => role === changed) ?? repeated.at(-1);
}

export function ColumnsStep({
  statement,
  preview,
  onImporting,
  onImported,
}: {
  statement: Statement;
  preview: ImportPreview;
  onImporting: (importing: boolean) => void;
  onImported: (result: ImportResult) => void;
}) {
  const [choice, setChoice] = useState(() => proposedChoice(preview.proposed_mapping));
  const [changed, setChanged] = useState<Role>();
  const [reading, setReading] = useState<Reading>(() =>
    preview.interpreted_rows ? shownReading(preview) : { state: 'none' },
  );
  const [importing, setImporting] = useState(false);
  const [refused, setRefused] = useState<string>();
  const [confirmed, setConfirmed] = useState(false);
  const confirmation = useRef<HTMLInputElement>(null);
  // An answer to an earlier choice is dropped.
  const question = useRef(0);
  const focusMain = useFocusMain();

  const mappingOf = (columns: Choice): ColumnMapping => ({
    header_row: preview.header_row,
    date_column: columns.date,
    description_column: columns.description,
    amount_mode: 'signed',
    amount_column: columns.amount,
    positive_is_spending: false,
  });

  async function read(columns: Choice) {
    const current = ++question.current;
    if (!isComplete(columns) || repeatedRole(columns, undefined)) {
      setReading({ state: 'none' });
      return;
    }
    setReading(
      'rows' in reading
        ? { ...reading, state: 'asking' }
        : { state: 'asking', rows: [], mostlyMoneyIn: false },
    );
    let next: Reading;
    try {
      next = shownReading(await previewStatement(statement, mappingOf(columns)));
    } catch (failure) {
      next = { state: 'failed', problem: importProblem(failure) };
    }
    if (current === question.current) {
      setReading(next);
    }
  }

  function choose(role: Role, column: string) {
    const next = { ...choice, [role]: column };
    setChoice(next);
    setChanged(role);
    setRefused(undefined);
    setConfirmed(false);
    void read(next);
  }

  async function submit() {
    const busy = (value: boolean) => {
      setImporting(value);
      onImporting(value);
    };
    setRefused(undefined);
    busy(true);
    try {
      onImported(await importStatement(statement, mappingOf(choice), confirmed));
    } catch (failure) {
      if (failure instanceof ApiFailure && failure.code === 'money_in_unconfirmed' && 'rows' in reading) {
        // The button pressed is disabled now: the focus goes to what is missing.
        flushSync(() => {
          setConfirmed(false);
          setReading({ ...reading, mostlyMoneyIn: true });
          busy(false);
        });
        confirmation.current?.focus();
        return;
      }
      setRefused(importProblem(failure));
    }
    busy(false);
  }

  const wrong = repeatedRole(choice, changed);
  const mostlyMoneyIn = 'rows' in reading && reading.mostlyMoneyIn;
  const unconfirmed = mostlyMoneyIn && !confirmed;
  return (
    <Step heading={copy.heading}>
      <Message kind="info">
        <p>{preview.proposed_mapping ? copy.recognised : copy.unknown}</p>
      </Message>
      {preview.ignored_line_count > 0 && (
        <p className="note">
          {formatCounted(preview.ignored_line_count, copy.ignored, { row: String(preview.header_row) })}
        </p>
      )}
      <div className="fields fields--3">
        {ROLES.map((role) => (
          <SelectField
            key={role}
            label={copy[role]}
            error={role === wrong ? problems.mapping_invalid : undefined}
            value={choice[role]}
            disabled={importing}
            onChange={(event) => choose(role, event.target.value)}
          >
            {choice[role] === '' && <option value="">{copy.choose}</option>}
            {preview.columns.map((column) => (
              <option key={column} value={column}>
                {column}
              </option>
            ))}
          </SelectField>
        ))}
      </div>
      {reading.state === 'failed' && (
        <>
          <Message kind="danger">
            <p>{reading.problem}</p>
          </Message>
          <div>
            <Button
              onClick={() => {
                // This button is about to go away.
                focusMain();
                void read(choice);
              }}
            >
              {messages.errors.retry}
            </Button>
          </div>
        </>
      )}
      {(reading.state === 'shown' || reading.state === 'asking') && (
        <ReadingTable rows={reading.rows} asking={reading.state === 'asking'} />
      )}
      {mostlyMoneyIn && (
        <MoneyInWarning
          ref={confirmation}
          confirmed={confirmed}
          disabled={importing || reading.state === 'asking'}
          onConfirm={setConfirmed}
        />
      )}
      <RawTable preview={preview} choice={choice} />
      {refused && (
        <Message kind="danger">
          <p>{refused}</p>
        </Message>
      )}
      <div className="step__actions">
        <Button
          variant="primary"
          icon="upload"
          busy={importing}
          busyLabel={copy.submitting}
          disabled={reading.state !== 'shown' || unconfirmed}
          onClick={() => void submit()}
        >
          {copy.submit}
        </Button>
        {/* The warning can be out of sight, above or below this bar. */}
        {unconfirmed && <p className="note">{copy.moneyIn.pending}</p>}
      </div>
    </Step>
  );
}

/** The purchases of a card would become income, and nothing undoes it yet. */
function MoneyInWarning({
  ref,
  confirmed,
  disabled,
  onConfirm,
}: {
  ref: Ref<HTMLInputElement>;
  confirmed: boolean;
  disabled: boolean;
  onConfirm: (confirmed: boolean) => void;
}) {
  const id = useId();
  return (
    <div className="confirmation">
      <Message kind="warning" title={copy.moneyIn.title} bodyId={id}>
        <p>{copy.moneyIn.card}</p>
        <p>{copy.moneyIn.debits}</p>
        <p>{copy.moneyIn.right}</p>
      </Message>
      <CheckboxField
        ref={ref}
        label={copy.moneyIn.confirm}
        describedBy={id}
        checked={confirmed}
        disabled={disabled}
        onChange={(event) => onConfirm(event.target.checked)}
      />
    </div>
  );
}

/** The rows as the file has them; the columns in use say what for. */
function RawTable({ preview, choice }: { preview: ImportPreview; choice: Choice }) {
  const { columns, sample_rows: rows } = preview;
  const width = Math.max(columns.length, ...rows.map((row) => row.length));
  return (
    <Table
      caption={copy.raw}
      narrow="scroll"
      rows={[...rows.entries()]}
      rowKey={([index]) => index}
      columns={Array.from({ length: width }, (_, index): Column<[number, string[]]> => {
        const header = columns[index];
        // Two while the same column is chosen twice.
        const roles = ROLES.filter((name) => header !== undefined && choice[name] === header);
        return {
          key: String(index),
          header: header ?? copy.unnamed,
          tag: roles.map((name) => rowCopy[name]).join(' + ') || undefined,
          cell: ([, row]) => <bdi className="raw">{row[index]}</bdi>,
        };
      })}
    />
  );
}

/** The same rows as movements, or why one will be left out. */
function ReadingTable({ rows, asking }: { rows: readonly InterpretedRow[]; asking: boolean }) {
  return (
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
            direction && <Amount text={formatMoney(amount_cents)} direction={direction} />,
        },
      ]}
    />
  );
}
