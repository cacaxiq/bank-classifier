import { useId, useState, type ReactNode, type Ref } from 'react';
import { Link } from 'react-router';
import type { FoundInOtherAccount, InterpretedRow, MappingNotRemembered } from '../../api/client';
import { CheckboxField } from '../../components/Field';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { formatCount, formatCounted, formatDayOf } from '../../format';
import { messages } from '../../messages';

/** Where an import is deleted. */
const HISTORY_PATH = '/historico';
/** More equal rows than these are no coincidence. */
const MOST_BY_CHANCE = 2;
const { moneyIn, otherAccount, notRemembered } = messages.import;
const { nothingReadable } = messages.import.columns;

type RejectReason = NonNullable<InterpretedRow['reject_reason']>;

type Answer = {
  ref: Ref<HTMLInputElement>;
  confirmed: boolean;
  disabled: boolean;
  onConfirm: (confirmed: boolean) => void;
};

/** A warning, and the box that says she has read it: nothing is imported before. */
function Confirmation({
  title,
  label,
  children,
  ref,
  confirmed,
  disabled,
  onConfirm,
}: Answer & { title: ReactNode; label: string; children: ReactNode }) {
  const id = useId();
  return (
    <div className="confirmation">
      <Message kind="warning" title={title} bodyId={id}>
        {children}
      </Message>
      <CheckboxField
        ref={ref}
        label={label}
        describedBy={id}
        checked={confirmed}
        disabled={disabled}
        onChange={(event) => onConfirm(event.target.checked)}
      />
    </div>
  );
}

/**
 * The purchases of a card would become income. `sign`: how the sign is chosen, or
 * that two columns tell it, in the step that shows this, so that it never names what is not in sight.
 */
export function MoneyInWarning({ sign, ...answer }: Answer & { sign: keyof typeof moneyIn.card }) {
  return (
    <Confirmation title={moneyIn.title} label={moneyIn.confirm} {...answer}>
      <p>{moneyIn.card[sign]}</p>
      {/* With two columns there is no column of debits alone. */}
      {!sign.startsWith('columns') && <p>{moneyIn.debits}</p>}
      <p>{moneyIn.right}</p>
    </Confirmation>
  );
}

/**
 * One thing at a time: when the first reading of the file asks for this
 * confirmation, the rest of the step is `held` back until she gives it.
 * `opened`: it was, and is in sight now, whatever she does with the box.
 */
export function useOneAtATime(first: FoundInOtherAccount | undefined, confirmed: boolean | undefined) {
  const [asked] = useState(first?.confirmation_required === true && !confirmed);
  const [held, setHeld] = useState(asked);
  if (held && confirmed) {
    setHeld(false);
  }
  return { held, opened: asked && !held };
}

/**
 * Rows of the file are in another account. Nobody knows which of the two is
 * wrong, so the way out of both is given. A warning with its box when the
 * application asks for a confirmation; otherwise she is only told, and that
 * one or two equal rows can be a coincidence.
 */
export function OtherAccountNote({
  found,
  chosen,
  answer,
}: {
  found: FoundInOtherAccount;
  /** The name of the account the file is for. */
  chosen: string;
  answer: Answer;
}) {
  const values = {
    account: <bdi>{found.account_name}</bdi>,
    chosen: <bdi>{chosen}</bdi>,
    file: <bdi>{found.import_file_name}</bdi>,
    date: formatDayOf(found.imported_at),
    found: formatCount(found.row_count),
    total: formatCount(found.file_row_count),
    imports: formatCount(found.import_count),
    rows: formatCount(found.import_row_count),
  };
  const many = found.import_count > 1;
  const rows = many
    ? otherAccount.manyImports
    : formatCounted(found.row_count, otherAccount.rows, { total: formatCount(found.file_row_count) });
  const toHistory = <Link to={HISTORY_PATH}>{otherAccount.history}</Link>;
  if (!found.confirmation_required) {
    return (
      <Message kind="info" title={<FilledText text={formatCounted(found.row_count, otherAccount.some)} values={values} />}>
        <p>
          <FilledText text={found.file_row_count === 1 ? otherAccount.few.only : rows} values={values} />
        </p>
        {found.row_count <= MOST_BY_CHANCE && <p>{otherAccount.few.chance}</p>}
        <p>
          {otherAccount.few.wrong} {toHistory}
        </p>
      </Message>
    );
  }
  const text = (
    <>
      <p>
        <FilledText text={rows} values={values} />
      </p>
      <p>
        <FilledText text={many ? otherAccount.wrongManyBefore : otherAccount.wrongBefore} values={values} />{' '}
        {toHistory}
      </p>
      <p>
        <FilledText text={otherAccount.wrongNow} values={values} />
      </p>
      <p>{otherAccount.twice}</p>
    </>
  );
  return (
    <Confirmation title={<FilledText text={otherAccount.title} values={values} />} label={otherAccount.confirm} {...answer}>
      {text}
    </Confirmation>
  );
}

/** Says, to who does not see it, that what the warning held back has appeared. */
export const NowInSight = ({ shown }: { shown: boolean }) => (
  <p className="visually-hidden" role="status">
    {shown && otherAccount.opened}
  </p>
);

/** Why she will choose the columns again the next time. */
export function NotRemembered({ reason }: { reason: MappingNotRemembered }) {
  return (
    <p className="note" role="status">
      {notRemembered[reason]}
    </p>
  );
}

/** No row of the file can be read: why, by what is wrong with most of the first ones. */
export function NothingReadable({ rows }: { rows: readonly InterpretedRow[] }) {
  const reasons = rows.flatMap(({ reject_reason }) => reject_reason ?? []);
  const times = (reason: RejectReason) => reasons.filter((other) => other === reason).length;
  const most = reasons.reduce<RejectReason | undefined>(
    (found, reason) => (found === undefined || times(reason) > times(found) ? reason : found),
    undefined,
  );
  return (
    <Message kind="warning" title={nothingReadable.title}>
      {most && <p>{nothingReadable[most]}</p>}
    </Message>
  );
}
