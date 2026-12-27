import { Fragment, useId, useRef, useState } from 'react';
import {
  previewStatement,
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
import { MoneyInWarning, NotRemembered, NowInSight, OtherAccountNote, useOneAtATime } from './Confirmation';
import { importProblem } from './problems';
import { ReadingTable } from './ReadingTable';
import { Step } from './Step';
import { useImport } from './useImport';

const { columns: copy, row: rowCopy, problems } = messages.import;

const SIGNS = (['spending', 'received'] as const).map((value) => ({ value, label: copy.sign[value] }));

const ROLES = ['date', 'description', 'amount'] as const;
type Role = (typeof ROLES)[number];
/** The column chosen for each role; empty while none is. */
type Choice = Readonly<Record<Role, string>>;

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
  | { state: 'failed'; problem: string };

function proposedChoice(mapping: ColumnMapping | undefined): Choice {
  return {
    date: mapping?.date_column ?? '',
    description: mapping?.description_column ?? '',
    amount: mapping?.amount_column ?? '',
  };
}

const readingOf = ({ interpreted_rows: rows, mostly_money_in }: ImportPreview): Reading =>
  rows ? { state: 'shown', rows, mostlyMoneyIn: mostly_money_in ?? false } : { state: 'none' };

const isComplete = (choice: Choice) => ROLES.every((role) => choice[role] !== '');

/** The role to correct when a column has two: the last one changed, if it can. */
function repeatedRole(choice: Choice, changed: Role | undefined): Role | undefined {
  const repeated = ROLES.filter(
    (role) => choice[role] !== '' && ROLES.some((other) => other !== role && choice[other] === choice[role]),
  );
  return repeated.find((role) => role === changed) ?? repeated.at(-1);
}

/** What is said above the columns: why she is asked for them. */
function Reason({ preview, remapping }: { preview: ImportPreview; remapping: boolean }) {
  if (preview.layout_changed) {
    return (
      <Message kind="warning">
        <p>{copy.layoutChanged}</p>
        {preview.proposed_mapping && <p>{copy.recognised}</p>}
      </Message>
    );
  }
  return (
    <Message kind="info">
      <p>{remapping ? copy.remapping : preview.proposed_mapping ? copy.recognised : copy.unknown}</p>
    </Message>
  );
}

export function ColumnsStep({
  statement,
  account,
  preview,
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
  const remembered = preview.remembered_mapping;
  /** She has chosen to do it again, though the remembered one fits. */
  const remapping = remembered !== undefined && !preview.layout_changed;
  const [choice, setChoice] = useState(() =>
    proposedChoice(preview.proposed_mapping ?? (remapping ? remembered : undefined)),
  );
  const [changed, setChanged] = useState<Role>();
  const [sign, setSign] = useState<Sign>(() => ({
    hers: remapping ? remembered.positive_is_spending : undefined,
    ofFile: preview.proposed_mapping?.positive_is_spending,
    asked: preview.sign_undecided,
  }));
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
    amount_mode: 'signed',
    amount_column: columns.amount,
    positive_is_spending: positiveIsSpending,
  });

  async function read(columns: Choice, { hers }: Sign) {
    const current = ++question.current;
    if (!isComplete(columns) || repeatedRole(columns, undefined)) {
      setReading({ state: 'none' });
      setLatest((last) => ({ ...last, found_in_other_account: undefined, mapping_not_remembered: undefined }));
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
        if (hers === undefined) {
          setSign({ ofFile: answer.proposed_mapping?.positive_is_spending, asked: answer.sign_undecided });
        }
      }
    } catch (failure) {
      if (current === question.current) {
        setReading({ state: 'failed', problem: importProblem(failure) });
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
  function chooseSign(hers: boolean) {
    setSignCleared(false);
    change(choice, { ...sign, hers });
  }

  const wrong = repeatedRole(choice, changed);
  const mostlyMoneyIn = 'rows' in reading && reading.mostlyMoneyIn;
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
  const rest = (
    <>
      <Reason preview={preview} remapping={remapping} />
      {/* It stops nothing: after what does. */}
      {!found?.confirmation_required && elsewhere}
      {preview.ignored_line_count > 0 && (
        <p className="note">
          {formatCounted(preview.ignored_line_count, copy.ignored, { row: String(preview.header_row) })}
        </p>
      )}
      <div className="fields fields--3">
        {ROLES.map((role) => (
          <Fragment key={role}>
            <SelectField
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
            disabled={importing}
            onChoose={(value) => chooseSign(value === 'spending')}
          />
        ) : (
          <CheckboxField
            label={copy.sign.label}
            describedBy={signNoted ? signId : undefined}
            checked={chosenSign ?? false}
            disabled={importing}
            onChange={({ target }) => chooseSign(target.checked)}
          />
        )}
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
      {mostlyMoneyIn && (
        <MoneyInWarning
          sign={sign.asked ? 'choice' : 'box'}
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
          disabled={reading.state !== 'shown' || unconfirmed > 0}
          onClick={() => void submit(mappingOf(choice, chosenSign ?? false))}
        >
          {copy.submit}
        </Button>
        {/* The warning can be out of sight, above or below this bar. */}
        {!held && sign.asked && chosenSign === undefined ? (
          <p className="note">{copy.sign.missing}</p>
        ) : (
          unconfirmed > 0 && <p className="note">{formatCounted(unconfirmed, copy.pending)}</p>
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
