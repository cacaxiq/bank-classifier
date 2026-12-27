import type { Account, Summary } from '../api/client';
import { ButtonLink } from '../components/Button';
import { FilledText } from '../components/FilledText';
import { fillText, formatDate } from '../format';
import { messages } from '../messages';
import { importInto } from './transactions/address';

const { importFor, nothingMissing, unmatchedPayment } = messages.evolution.behind;

/**
 * The accounts whose statement stops before that of the others: which one,
 * until when, what may be missing, the bill that proves it when there is one,
 * and the import with it already chosen. What to do when nothing is missing, or
 * that something is, is one press away. The same in "Evolução" and
 * "Relatório", each with its own `sentences`.
 */
export function AccountsBehind({
  behind,
  sentences,
  accounts,
}: {
  behind: Summary['accounts_behind'];
  /** With `{account}` and `{date}`. */
  sentences: Readonly<Record<Account['type'], string>>;
  /** All of them: the only checking account with movements is told for as long as it is behind. */
  accounts: readonly Account[];
}) {
  const checkings = accounts.filter(({ type, last_movement_date }) => type === 'checking' && last_movement_date !== undefined).length;
  return behind.map(
    ({
      account_id: id,
      account_name: name,
      account_type: type,
      last_movement_date: date,
      unmatched_payment_date: paid,
    }) => (
      <div key={id} className="behind">
        <p>
          <FilledText text={sentences[type]} values={{ account: <bdi>{name}</bdi>, date: formatDate(date) }} />
          {paid !== undefined && ` ${fillText(unmatchedPayment, { date: formatDate(paid) })}`}
        </p>
        <ButtonLink to={importInto(id)} variant="secondary" icon="upload">
          {/* One button for each account: out of its sentence it still says which. */}
          {messages.transactions.import}{' '}
          <span className="visually-hidden">{fillText(importFor, { account: name })}</span>
        </ButtonLink>
        <details>
          <summary>{nothingMissing.question}</summary>
          <p>
            {paid === undefined
              ? nothingMissing[type === 'checking' && checkings === 1 ? 'onlyChecking' : type]
              : fillText(nothingMissing.proven, { date: formatDate(paid) })}
          </p>
        </details>
      </div>
    ),
  );
}
