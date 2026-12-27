import { useState } from 'react';
import { Navigate } from 'react-router';
import type { Account } from '../api/client';
import { Button, ButtonLink } from '../components/Button';
import { FilledText } from '../components/FilledText';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { messages } from '../messages';
import { AccountDialog } from './accounts/AccountDialog';
import { AccountsPanel, NoTransactionsPanel } from './accounts/AccountsPanel';
import { AccountsFailed, useAccounts } from './accounts/useAccounts';
import { importInto } from './transactions/address';

const copy = messages.accounts;

export function AccountsScreen() {
  const [accounts, reload, add] = useAccounts();

  if (accounts === 'failed') {
    return <AccountsFailed heading={copy.title} onRetry={reload} />;
  }
  if (accounts !== 'loading' && accounts.length === 0) {
    // The first run creates the first one.
    return <Navigate to="/" replace />;
  }
  return <Accounts accounts={accounts === 'loading' ? undefined : accounts} onCreated={add} />;
}

/** Every account, and a new one: also the start, while there is no movement. */
export function Accounts({
  accounts,
  onCreated,
}: {
  /** Undefined while they are on their way. */
  accounts: readonly Account[] | undefined;
  onCreated: (account: Account) => void;
}) {
  const [creating, setCreating] = useState(false);
  const [created, setCreated] = useState<Account>();
  const noTransactions = accounts?.every(({ transaction_count }) => transaction_count === 0) ?? false;
  return (
    <Page
      heading={copy.title}
      lede={copy.lede}
      actions={
        // While there is nothing imported, importing is the main action.
        <Button variant={noTransactions ? 'secondary' : 'primary'} icon="plus" onClick={() => setCreating(true)}>
          {copy.create}
        </Button>
      }
    >
      {created && (
        <Message
          key={created.id}
          kind="success"
          title={<FilledText text={copy.created} values={{ name: <bdi>{created.name}</bdi> }} />}
          action={
            !noTransactions && (
              <ButtonLink to={importInto(created.id)} variant="secondary" icon="upload">
                {copy.import}
              </ButtonLink>
            )
          }
          onClose={() => setCreated(undefined)}
        >
          <p>{copy.next[created.type]}</p>
        </Message>
      )}
      <AccountsPanel accounts={accounts} />
      {noTransactions && <NoTransactionsPanel accountId={created?.id} />}
      {creating && (
        <AccountDialog
          onCancel={() => setCreating(false)}
          onCreated={(account) => {
            setCreating(false);
            setCreated(account);
            onCreated(account);
          }}
        />
      )}
    </Page>
  );
}
