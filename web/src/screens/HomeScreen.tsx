import { ButtonLink } from '../components/Button';
import { Loading } from '../components/Loading';
import { Page } from '../components/Page';
import { EmptyState, Panel } from '../components/Panel';
import { Table } from '../components/Table';
import { formatCount } from '../format';
import { messages } from '../messages';
import { AccountsFailed, useAccounts } from './accounts';
import { FirstRunScreen } from './FirstRunScreen';
import { TransactionsScreen } from './TransactionsScreen';

const copy = messages.accounts;

/**
 * The start: the movements, once there is one; until then the person's
 * accounts or, while there is none, the first run.
 */
export function HomeScreen() {
  const [accounts, reload] = useAccounts();

  if (accounts === 'loading') {
    return <Loading />;
  }
  if (accounts === 'failed') {
    return <AccountsFailed heading={copy.title} onRetry={reload} />;
  }
  if (accounts.length === 0) {
    return <FirstRunScreen onCreated={reload} />;
  }
  if (accounts.some(({ transaction_count }) => transaction_count > 0)) {
    return <TransactionsScreen />;
  }
  return (
    <Page heading={copy.title}>
      <Panel>
        <Table
          caption={copy.title}
          captionHidden
          rows={accounts}
          rowKey={({ id }) => id}
          columns={[
            { key: 'name', header: copy.name, rowHeader: true, cell: ({ name }) => <bdi>{name}</bdi> },
            { key: 'type', header: copy.type, cell: ({ type }) => copy.types[type] },
            {
              key: 'transactions',
              header: copy.transactions,
              align: 'end',
              cell: ({ transaction_count }) => formatCount(transaction_count),
            },
          ]}
        />
      </Panel>
      <Panel>
        <EmptyState
          title={copy.noTransactions.title}
          action={
            <ButtonLink to="/importar" icon="upload">
              {copy.import}
            </ButtonLink>
          }
        >
          {copy.noTransactions.text}
        </EmptyState>
      </Panel>
    </Page>
  );
}
