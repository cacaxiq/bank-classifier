import { useState } from 'react';
import { useLocation } from 'react-router';
import { Loading } from '../components/Loading';
import { messages } from '../messages';
import { AccountsFailed, useAccounts } from './accounts/useAccounts';
import { Accounts } from './AccountsScreen';
import { startsAgain } from './deleted';
import { FirstRunScreen } from './FirstRunScreen';
import { TransactionsScreen } from './TransactionsScreen';

/**
 * The start: the movements, once there is one; until then the person's
 * accounts or, while there is none, the first run.
 */
export function HomeScreen() {
  const { state, key } = useLocation();
  // Everything was deleted and she was already here: nothing read before is kept.
  const [startedAt, setStartedAt] = useState('start');
  if (startsAgain(state) && startedAt !== key) {
    setStartedAt(key);
  }
  return <Start key={startedAt} />;
}

function Start() {
  const [accounts, reload, add, remove] = useAccounts();

  if (accounts === 'loading') {
    return <Loading />;
  }
  if (accounts === 'failed') {
    return <AccountsFailed heading={messages.accounts.title} onRetry={reload} />;
  }
  if (accounts.length === 0) {
    return <FirstRunScreen onCreated={reload} />;
  }
  if (accounts.some(({ transaction_count }) => transaction_count > 0)) {
    return <TransactionsScreen />;
  }
  return <Accounts accounts={accounts} onCreated={add} onDeleted={remove} onLastDeleted={reload} />;
}
