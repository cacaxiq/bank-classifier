import type { Account } from '../../api/client';
import { SelectField } from '../../components/Field';
import { messages } from '../../messages';

const copy = messages.transactions.account;

/** Everything in this screen is of all the accounts, or of the one chosen here. */
export function AccountFilter({
  accounts,
  accountId,
  onChoose,
}: {
  accounts: readonly Account[];
  /** Undefined for all of them. */
  accountId: string | undefined;
  onChoose: (accountId: string | undefined) => void;
}) {
  const known = accountId === undefined || accounts.some(({ id }) => id === accountId);
  return (
    <div className="order">
      <SelectField label={copy.label} value={accountId ?? ''} onChange={({ target }) => onChoose(target.value || undefined)}>
        <option value="">{copy.all}</option>
        {accounts.map(({ id, name }) => (
          <option key={id} value={id}>
            {name}
          </option>
        ))}
        {/* An address from before it was deleted. */}
        {!known && <option value={accountId}>{copy.unknown}</option>}
      </SelectField>
    </div>
  );
}
