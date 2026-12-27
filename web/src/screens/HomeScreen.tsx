import { useEffect, useState } from 'react';
import { listAccounts, type Account } from '../api/client';
import { Button } from '../components/Button';
import { Loading } from '../components/Loading';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { Panel } from '../components/Panel';
import { useFocusMain } from '../components/Shell';
import { Table } from '../components/Table';
import { formatCount } from '../format';
import { messages } from '../messages';
import { FirstRunScreen } from './FirstRunScreen';

const copy = messages.accounts;

/** The start: the person's accounts or, while there is none, the first run. */
export function HomeScreen() {
  const focusMain = useFocusMain();
  const [accounts, setAccounts] = useState<Account[] | 'loading' | 'failed'>('loading');

  useEffect(() => {
    if (accounts !== 'loading') {
      return;
    }
    let current = true;
    listAccounts().then(
      (list) => current && setAccounts(list),
      () => current && setAccounts('failed'),
    );
    return () => {
      current = false;
    };
  }, [accounts]);

  /** What had the focus is about to go away with its screen. */
  function reload() {
    focusMain();
    setAccounts('loading');
  }

  if (accounts === 'loading') {
    return <Loading />;
  }
  if (accounts === 'failed') {
    return (
      <Page heading={copy.title}>
        <Message kind="danger">
          <p>{messages.errors.unexpected}</p>
        </Message>
        <div>
          <Button onClick={reload}>{messages.errors.retry}</Button>
        </div>
      </Page>
    );
  }
  if (accounts.length === 0) {
    return <FirstRunScreen onCreated={reload} />;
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
            { key: 'name', header: copy.name, rowHeader: true, cell: ({ name }) => name },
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
    </Page>
  );
}
