import { useEffect, useRef, useState } from 'react';
import { Navigate, useNavigate } from 'react-router';
import { ApiFailure, deleteAccount, type Account } from '../api/client';
import { Button, ButtonLink } from '../components/Button';
import { FilledText } from '../components/FilledText';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { useFocusMain } from '../components/Shell';
import { messages } from '../messages';
import { AccountDeletion } from './accounts/AccountDeletion';
import { AccountDialog } from './accounts/AccountDialog';
import { AccountsPanel, NoTransactionsPanel } from './accounts/AccountsPanel';
import { AccountsFailed, useAccounts } from './accounts/useAccounts';
import { deletedText, firstRunAfter, HOME_PATH } from './deleted';
import { importInto } from './transactions/address';

const copy = messages.accounts;

export function AccountsScreen() {
  const [accounts, reload, add, remove] = useAccounts();

  if (accounts === 'failed') {
    return <AccountsFailed heading={copy.title} onRetry={reload} />;
  }
  if (accounts !== 'loading' && accounts.length === 0) {
    // The first run creates the first one.
    return <Navigate to={HOME_PATH} replace />;
  }
  return (
    <Accounts
      accounts={accounts === 'loading' ? undefined : accounts}
      onCreated={add}
      onDeleted={remove}
      onLastDeleted={reload}
    />
  );
}

/** How many movements went with the account, or that it was not there any more. */
type Deleted = { removed: number } | 'gone';

/** Every account, a new one, and one that goes: also the start, while there is no movement. */
export function Accounts({
  accounts,
  onCreated,
  onDeleted,
  onLastDeleted,
}: {
  /** Undefined while they are on their way. */
  accounts: readonly Account[] | undefined;
  onCreated: (account: Account) => void;
  onDeleted: (id: string) => void;
  /** There is none left. The start, with the first run, is already the address. */
  onLastDeleted: () => void;
}) {
  const focusMain = useFocusMain();
  const navigate = useNavigate();
  const [creating, setCreating] = useState(false);
  const [created, setCreated] = useState<Account>();
  const [asking, setAsking] = useState<Account>();
  const [deleting, setDeleting] = useState<'busy' | 'failed'>();
  const [deleted, setDeleted] = useState<{ what: Deleted; key: number }>();
  const noTransactions = accounts?.every(({ transaction_count }) => transaction_count === 0) ?? false;

  const leaving = useRef(false);
  // Once the dialog has closed and given the focus back to a button that is no longer there.
  useEffect(() => {
    if (!asking && leaving.current) {
      leaving.current = false;
      focusMain();
    }
  }, [asking, focusMain]);
  // Without any account left the first run takes the place of all this, dialog included.
  useEffect(
    () => () => {
      if (leaving.current) {
        focusMain();
      }
    },
    [focusMain],
  );

  function finish(what: Deleted) {
    const { id } = asking!;
    // The row went away with its button. What was done is said at the top.
    leaving.current = true;
    if (what !== 'gone' && accounts?.every((one) => one.id === id)) {
      void navigate(HOME_PATH, { replace: true, state: firstRunAfter(what.removed) });
      onLastDeleted();
      return;
    }
    setAsking(undefined);
    setCreated((last) => (last?.id === id ? undefined : last));
    setDeleted((last) => ({ what, key: (last?.key ?? 0) + 1 }));
    onDeleted(id);
  }
  async function remove({ id }: Account) {
    setDeleting('busy');
    try {
      const { removed_transactions: removed } = await deleteAccount(id);
      finish({ removed });
    } catch (failure) {
      if (failure instanceof ApiFailure && failure.code === 'not_found') {
        finish('gone');
      } else {
        setDeleting('failed');
      }
    }
  }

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
      {deleted && (
        <DeletedMessage key={`deleted-${deleted.key}`} deleted={deleted.what} onClose={() => setDeleted(undefined)} />
      )}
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
      <AccountsPanel
        accounts={accounts}
        onDelete={(account) => {
          setDeleting(undefined);
          setAsking(account);
        }}
      />
      {noTransactions && <NoTransactionsPanel accountId={created?.id} />}
      {creating && (
        <AccountDialog
          onCancel={() => setCreating(false)}
          onCreated={(account) => {
            setCreating(false);
            setDeleted(undefined);
            setCreated(account);
            onCreated(account);
          }}
        />
      )}
      {asking && (
        <AccountDeletion
          account={asking}
          state={deleting}
          onConfirm={() => void remove(asking)}
          onCancel={() => setAsking(undefined)}
          onGone={() => finish('gone')}
        />
      )}
    </Page>
  );
}

function DeletedMessage({ deleted, onClose }: { deleted: Deleted; onClose: () => void }) {
  if (deleted === 'gone') {
    return <Message kind="info" title={copy.gone} onClose={onClose} />;
  }
  return <Message kind="success" title={deletedText(deleted.removed)} onClose={onClose} />;
}
