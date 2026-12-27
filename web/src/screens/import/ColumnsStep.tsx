import { Fragment, useId, useRef, useState } from 'react';
import {
  previewStatement,
  previewWithHeader,
  type Account,
  type ColumnMapping,
  type ImportPreview,
  type ImportResult,
  type InterpretedRow,
  type Statement,
} from '../../api/client';
import { Button } from '../../components/Button';
import { CheckboxField, ChoiceField, SelectField } from '../../components/Field';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { useFocusMain } from '../../components/Shell';
import { Table, type Column } from '../../components/Table';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import {
  MoneyInWarning,
  NothingReadable,
  NotRemembered,
  NowInSight,
  OtherAccountNote,
  useOneAtATime,
} from './Confirmation';
import { HeaderRow } from './HeaderRow';
import { headerProblem, importProblem, needsTwoColumns } from './problems';
import { LeftOut, OtherSheets } from './LeftOut';
import { ReadingTable } from './ReadingTable';
import { Step } from './Step';
import { useImport } from './useImport';

const { columns: copy, row: rowCopy, problems } = messages.import;

const SIGNS = (['spending', 'received'] as const).map((value) => ({ value, label: copy.sign[value] }));

type Mode = ColumnMapping['amount_mode'];
const MODES = (['signed', 'debit_credit'] as const).map((value) => ({ value, label: copy.amountMode[value] }));

/** What is asked of the columns, by how the file writes its amounts. */
const ROLES = {
  signed: ['date', 'description', 'amount'],
  debit_credit: ['date', 'description', 'debit', 'credit'],
} as const;
type Role = (typeof ROLES)[Mode][number];
/** The column chosen for each role, empty while none is. What the other mode has is kept, for her to come back to. */
type Choice = Readonly<Record<Role, string> & { mode: Mode }>;

/** Whether positive amounts are spending: what she said or, before that, what the file tells. */
type Sign = {
  hers?: boolean;
  ofFile?: boolean;
  /** The file does not tell: she was asked, with neither side chosen. */
  asked: boolean;
};

/** The reading of the current choice, or why there is none to show. */
type Reading =
  /** The columns are not chosen yet, or the sign is not. */
  | { state: 'none' }
  | { state: 'shown' | 'asking'; rows: readonly InterpretedRow[]; mostlyMoneyIn: boolean }
  /** `ofAmount`: it is the column of the amount that is wrong, and is said beside it. */
  | { state: 'failed'; problem: string; ofAmount: boolean };

function proposedChoice(mapping: ColumnMapping | undefined): Choice {
  return {
    mode: mapping?.amount_mode ?? 'signed',
    date: mapping?.date_column ?? '',
    description: mapping?.description_column ?? '',
    amount: mapping?.amount_column ?? '',
    debit: mapping?.debit_column ?? '',
    credit: mapping?.credit_column ?? '',
  };
}

/** She has chosen to do it again, though the remembered one fits. */
const isRemapping = ({ remembered_mapping, layout_changed }: ImportPreview) =>
  remembered_mapping !== undefined && !layout_changed;

/** What is chosen when a file, or a file with another header, has just been read. */
function startOf(preview: ImportPreview): { choice: Choice; sign: Sign } {
  const remembered = isRemapping(preview) ? preview.remembered_mapping : undefined;
  return {
    choice: proposedChoice(preview.proposed_mapping ?? remembered),
    sign: {
      hers: remembered?.positive_is_spending,
      ofFile: preview.proposed_mapping?.positive_is_spending,
      asked: preview.sign_undecided,
    },
  };
}

const readingOf = ({ interpreted_rows: rows, mostly_money_in }: ImportPreview): Reading =>
  rows ? { state: 'shown', rows, mostlyMoneyIn: mostly_money_in ?? false } : { state: 'none' };

const isComplete = (choice: Choice) => ROLES[choice.mode].every((role) => choice[role] !== '');

/** The role to correct when a column has two: the last one changed, if it can. */
function repeatedRole(choice: Choice, changed: Role | undefined): Role | undefined {
  const roles: readonly Role[] = ROLES[choice.mode];
  const repeated = roles.filter(
    (role) => choice[role] !== '' && roles.some((other) => other !== role && choice[other] === choice[role]),
  );
  return repeated.find((role) => role === changed) ?? repeated.at(-1);
}

/** What is said above the columns: why she is asked for them, or why none of them can be used. */
function Reason({
  preview,
  remapping,
  unreadable,
}: {
  preview: ImportPreview;
  remapping: boolean;
  /** The first rows, when no row of the file can be read. */
  unreadable: readonly InterpretedRow[] | undefined;
}) {
  const nothingReadable = unreadable && <NothingReadable rows={unreadable} />;
  if (preview.layout_changed) {
    return (
      <>
        <Message kind="warning">
          <p>{copy.layoutChanged}</p>
          {preview.proposed_mapping && !unreadable && <p>{copy.recognised}</p>}
        </Message>
        {nothingReadable}
      </>
    );
  }
  return (
    nothingReadable ?? (
      <Message kind="info">
        <p>{remapping ? copy.remapping : preview.proposed_mapping ? copy.recognised : copy.unknown}</p>
      </Message>
    )
  );
}

export function ColumnsStep({
  statement,
  account,
  preview: first,
  importConfirmed,
  onImporting,
  onImported,
}: {
  statement: Statement;
  /** The one the file is for. */
  account: Pick<Account, 'name' | 'type'>;
  preview: ImportPreview;
  /** The import in another account that she confirmed before asking to choose the columns again. */
  importConfirmed?: string;
  onImporting: (importing: boolean) => void;
  onImported: (result: ImportResult) => void;
}) {
  /** The file as it was read with the header in use. */
  const [preview, setPreview] = useState(first);
  const remembered = preview.remembered_mapping;
  const remapping = isRemapping(preview);
  const [choice, setChoice] = useState(() => startOf(first).choice);
  const [changed, setChanged] = useState<Role>();
  const [sign, setSign] = useState(() => startOf(first).sign);
  /** Another line for the header: being read, in use because she chose it, or not read. */
  const [header, setHeader] = useState<{ asked?: number; chosen?: boolean; problem?: string }>({});
  /** Another column of amounts has cleared the sign that was in sight. */
  const [signCleared, setSignCleared] = useState(false);
  const [reading, setReading] = useState<Reading>(() => readingOf(preview));
  /** What the last answer says besides the rows. */
  const [latest, setLatest] = useState(preview);
  const { importing, refused, confirmed, answerTo, forget, submit } = useImport({
    statement,
    found: latest.found_in_other_account,
    importConfirmed,
    onImporting,
    onImported,
    onUnconfirmed: (what) =>
      what === 'moneyIn'
        ? setReading((last) => ('rows' in last ? { ...last, mostlyMoneyIn: true } : last))
        : read(choice, sign),
  });
  // An answer to an earlier choice is dropped.
  const question = useRef(0);
  const focusMain = useFocusMain();
  const signId = useId();

  const chosenSign = sign.hers ?? sign.ofFile;
  const mappingOf = (columns: Choice, positiveIsSpending: boolean | undefined): ColumnMapping => ({
    header_row: preview.header_row,
    date_column: columns.date,
    description_column: columns.description,
    amount_mode: columns.mode,
    // With two columns, the column says which side it is: there is no sign to choose.
    ...(columns.mode === 'signed'
      ? { amount_column: columns.amount, positive_is_spending: positiveIsSpending }
      : { debit_column: columns.debit, credit_column: columns.credit, positive_is_spending: false }),
  });

  async function read(columns: Choice, { hers }: Sign) {
    const current = ++question.current;
    if (!isComplete(columns) || repeatedRole(columns, undefined)) {
      setReading({ state: 'none' });
      setLatest((last) => ({
        ...last,
        found_in_other_account: undefined,
        mapping_not_remembered: undefined,
        rejected_row_count: undefined,
      }));
      return;
    }
    setReading(
      'rows' in reading
        ? { ...reading, state: 'asking' }
        : { state: 'asking', rows: [], mostlyMoneyIn: false },
    );
    try {
      // Without her sign the application answers with the one of the file, or that it does not tell.
      const answer = await previewStatement(statement, mappingOf(columns, hers));
      if (current === question.current) {
        setReading(readingOf(answer));
        setLatest(answer);
        if (columns.mode === 'signed' && hers === undefined) {
          setSign({ ofFile: answer.proposed_mapping?.positive_is_spending, asked: answer.sign_undecided });
        }
      }
    } catch (failure) {
      if (current === question.current) {
        setReading({ state: 'failed', problem: importProblem(failure), ofAmount: needsTwoColumns(failure) });
      }
    }
  }

  /** Reads the file again with another line as the header: its columns are others, and so is all that follows. */
  async function chooseHeader(row: number) {
    const current = ++question.current;
    setHeader({ asked: row });
    setReading(
      'rows' in reading ? { ...reading, state: 'asking' } : { state: 'asking', rows: [], mostlyMoneyIn: false },
    );
    forget();
    try {
      // The line the application had found needs no choice.
      const answer = await (row === first.header_row ? previewStatement(statement) : previewWithHeader(statement, row));
      if (current === question.current) {
        const start = startOf(answer);
        setPreview(answer);
        setLatest(answer);
        setChoice(start.choice);
        setSign(start.sign);
        setChanged(undefined);
        setSignCleared(false);
        setReading(readingOf(answer));
        setHeader({ chosen: true });
      }
    } catch (failure) {
      if (current === question.current) {
        setHeader({ problem: headerProblem(failure) });
        // What was there before is still what is chosen.
        void read(choice, sign);
      }
    }
  }

  function change(next: Choice, nextSign: Sign) {
    setChoice(next);
    setSign(nextSign);
    forget();
    void read(next, nextSign);
  }
  function choose(role: Role, column: string) {
    setChanged(role);
    if (role === 'amount') {
      const wasInSight = sign.asked ? chosenSign !== undefined : chosenSign === true;
      setSignCleared(wasInSight || (signCleared && !signProposed));
    }
    // Another column of amounts has a sign of its own.
    change({ ...choice, [role]: column }, role === 'amount' ? { asked: sign.asked } : sign);
  }
  function chooseMode(mode: Mode) {
    setChanged(undefined);
    setSignCleared(false);
    change({ ...choice, mode }, sign);
  }
  function chooseSign(hers: boolean) {
    setSignCleared(false);
    change(choice, { ...sign, hers });
  }

  const wrong = repeatedRole(choice, changed);
  const roles: readonly Role[] = ROLES[choice.mode];
  const signed = choice.mode === 'signed';
  /** Nothing below is of the header she has just chosen. */
  const locked = importing || header.asked !== undefined;
  const mostlyMoneyIn = 'rows' in reading && reading.mostlyMoneyIn;
  const unreadable = 'rows' in reading && latest.readable_row_count === 0 ? reading.rows : undefined;
  /** Of the whole file. With no row to import, the reason is already above. */
  const leftOut = 'rows' in reading && !unreadable ? (latest.rejected_row_count ?? 0) : 0;
  const { found_in_other_account: found, mapping_not_remembered: notRemembered } = latest;
  const { held, opened } = useOneAtATime(preview.found_in_other_account, confirmed.otherAccount);
  const unconfirmed = [
    mostlyMoneyIn && !held && !confirmed.moneyIn,
    found?.confirmation_required && !confirmed.otherAccount,
  ].filter(Boolean).length;
  const elsewhere = found && (
    <OtherAccountNote
      found={found}
      chosen={account.name}
      answer={answerTo('otherAccount', reading.state === 'asking')}
    />
  );
  // Duplicates are recognised by the date of the movement.
  const dateBefore = remembered?.date_column;
  const otherDate =
    dateBefore !== undefined && preview.columns.includes(dateBefore) && choice.date !== '' && choice.date !== dateBefore;
  /** What the file tells is still the choice: once she changes it, its sentence is not true. */
  const ofFile = chosenSign === sign.ofFile ? sign.ofFile : undefined;
  const signBefore = preview.layout_changed ? remembered?.positive_is_spending : undefined;
  const signSaid =
    ofFile !== undefined && signBefore !== undefined && ofFile !== signBefore
      ? copy.sign.otherThanBefore[ofFile ? 'spending' : 'received']
      : ofFile
        ? copy.sign.proposed
        : undefined;
  /** The other side of a card: it can be one, and is more often the wrong account. */
  const likeChecking = ofFile === false && account.type === 'credit_card' ? account : undefined;
  const signProposed = signSaid !== undefined || likeChecking !== undefined;
  // Until the reading is back the file can still propose a sign, and say so.
  const signToSay = signCleared && !signProposed && reading.state !== 'asking';
  const signNoted = signProposed || signToSay;
  function errorOf(role: Role): string | undefined {
    if (role === wrong) {
      return signed ? problems.mapping_invalid : problems.four_columns;
    }
    return role === 'amount' && reading.state === 'failed' && reading.ofAmount ? reading.problem : undefined;
  }
  const rest = (
    <>
      <Reason preview={preview} remapping={remapping} unreadable={unreadable} />
      <OtherSheets sheet={preview.sheet} />
      {/* It stops nothing: after what does. */}
      {!found?.confirmation_required && elsewhere}
      {preview.ignored_line_count > 0 && (
        <p className="note">
          {formatCounted(preview.ignored_line_count, copy.ignored, { row: String(preview.header_row) })}
        </p>
      )}
      <HeaderRow
        candidates={preview.header_candidates}
        row={header.asked ?? preview.header_row}
        reading={header.asked !== undefined}
        announced={header.chosen === true}
        problem={header.problem}
        disabled={importing}
        onChoose={(row) => void chooseHeader(row)}
      />
      <div className="choice-long">
        <ChoiceField
          label={copy.amountMode.label}
          options={MODES}
          value={choice.mode}
          disabled={locked}
          onChoose={chooseMode}
        />
      </div>
      <div className={signed ? 'fields fields--3' : 'fields fields--4'}>
        {roles.map((role) => (
          <Fragment key={role}>
            <SelectField
              label={copy[role]}
              error={errorOf(role)}
              value={choice[role]}
              disabled={locked}
              onChange={(event) => choose(role, event.target.value)}
            >
              {choice[role] === '' && <option value="">{copy.choose}</option>}
              {preview.columns.map((column) => (
                <option key={column} value={column}>
                  {column}
                </option>
              ))}
            </SelectField>
            {role === 'date' && otherDate && (
              <div className="fields__note">
                <Message kind="warning">
                  <p>
                    <FilledText text={copy.otherDate} values={{ column: <bdi>{dateBefore}</bdi> }} />
                  </p>
                </Message>
              </div>
            )}
          </Fragment>
        ))}
      </div>
      {signed && (
        <div className={sign.asked || signNoted ? 'sign sign--proposed' : 'sign'}>
          {/* Always there, so that what comes into it is announced. */}
          <div className="sign__said" id={signId} role="status">
            {signSaid && <p>{signSaid}</p>}
            {likeChecking && (
              <p>
                <FilledText text={copy.sign.likeChecking} values={{ account: <bdi>{likeChecking.name}</bdi> }} />
              </p>
            )}
            {signToSay && <p>{copy.sign.otherColumn}</p>}
          </div>
          {sign.asked ? (
            <ChoiceField
              label={copy.sign.question}
              hint={copy.sign.why}
              options={SIGNS}
              value={chosenSign === undefined ? undefined : chosenSign ? 'spending' : 'received'}
              disabled={locked}
              onChoose={(value) => chooseSign(value === 'spending')}
            />
          ) : (
            <CheckboxField
              label={copy.sign.label}
              describedBy={signNoted ? signId : undefined}
              checked={chosenSign ?? false}
              disabled={locked}
              onChange={({ target }) => chooseSign(target.checked)}
            />
          )}
        </div>
      )}
      {reading.state === 'failed' && !reading.ofAmount && (
        <>
          <Message kind="danger">
            <p>{reading.problem}</p>
          </Message>
          <div>
            <Button
              onClick={() => {
                // This button is about to go away.
                focusMain();
                void read(choice, sign);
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
      {leftOut > 0 && <LeftOut preview={latest} />}
      {mostlyMoneyIn && (
        <MoneyInWarning
          sign={!signed ? 'columns' : sign.asked ? 'choice' : 'box'}
          {...answerTo('moneyIn', reading.state === 'asking')}
        />
      )}
      {notRemembered && <NotRemembered reason={notRemembered} />}
      <RawTable preview={preview} choice={choice} />
    </>
  );
  return (
    <Step heading={copy.heading}>
      {found?.confirmation_required && elsewhere}
      <NowInSight shown={opened} />
      {!held && rest}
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
          disabled={reading.state !== 'shown' || unreadable !== undefined || unconfirmed > 0}
          onClick={() => void submit(mappingOf(choice, chosenSign ?? false))}
        >
          {copy.submit}
        </Button>
        {/* The warning can be out of sight, above or below this bar. */}
        {!held && unreadable ? (
          <p className="note">{copy.nothingReadable.title}</p>
        ) : !held && signed && sign.asked && chosenSign === undefined ? (
          <p className="note">{copy.sign.missing}</p>
        ) : (
          (unconfirmed > 0 || leftOut > 0) && (
            <p className="note">
              {unconfirmed > 0 ? formatCounted(unconfirmed, copy.pending) : formatCounted(leftOut, copy.willBeLeftOut)}
            </p>
          )
        )}
      </div>
    </Step>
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
        const roles = ROLES[choice.mode].filter((name) => header !== undefined && choice[name] === header);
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
