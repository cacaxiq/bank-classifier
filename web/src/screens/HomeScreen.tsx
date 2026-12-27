import { Loading } from '../components/Loading';
import { messages } from '../messages';
import { AccountsFailed, useAccounts } from './accounts/useAccounts';
import { Accounts } from './AccountsScreen';
import { FirstRunScreen } from './FirstRunScreen';
import { TransactionsScreen } from './TransactionsScreen';

/**
 * The start: the movements, once there is one; until then the person's
 * accounts or, while there is none, the first run.
 */
export function HomeScreen() {
  const [accounts, reload, add] = useAccounts();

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
  return <Accounts accounts={accounts} onCreated={add} />;
}
