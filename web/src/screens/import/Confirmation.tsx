import { useId, type ReactNode, type Ref } from 'react';
import type { FoundInOtherAccount, MappingNotRemembered } from '../../api/client';
import { CheckboxField } from '../../components/Field';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { formatCount, formatCounted } from '../../format';
import { messages } from '../../messages';

const { moneyIn, otherAccount, notRemembered } = messages.import;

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
 * The purchases of a card would become income. `sign`: how the sign is chosen
 * in the step that shows this, so that it never names what is not in sight.
 */
export function MoneyInWarning({ sign, ...answer }: Answer & { sign: keyof typeof moneyIn.card }) {
  return (
    <Confirmation title={moneyIn.title} label={moneyIn.confirm} {...answer}>
      <p>{moneyIn.card[sign]}</p>
      <p>{moneyIn.debits}</p>
      <p>{moneyIn.right}</p>
    </Confirmation>
  );
}

/** The account chosen is probably not the one of the file. */
export function OtherAccountWarning({ found, ...answer }: Answer & { found: FoundInOtherAccount }) {
  const account = <bdi>{found.account_name}</bdi>;
  return (
    <Confirmation
      title={<FilledText text={otherAccount.title} values={{ account }} />}
      label={otherAccount.confirm}
      {...answer}
    >
      <p>
        {formatCounted(found.row_count, otherAccount.rows, { total: formatCount(found.file_row_count) })}
      </p>
      <p>{otherAccount.twice}</p>
    </Confirmation>
  );
}

/** Why she will choose the columns again the next time. */
export function NotRemembered({ reason }: { reason: MappingNotRemembered }) {
  return (
    <p className="note" role="status">
      {notRemembered[reason]}
    </p>
  );
}
