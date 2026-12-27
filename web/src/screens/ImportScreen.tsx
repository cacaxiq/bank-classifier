import { useState } from 'react';
import { Navigate } from 'react-router';
import type { Account, ImportPreview, ImportResult, Statement } from '../api/client';
import { Loading } from '../components/Loading';
import { Page } from '../components/Page';
import { useFocusMain } from '../components/Shell';
import { messages } from '../messages';
import { AccountsFailed, useAccounts } from './accounts';
import { ColumnsStep } from './import/ColumnsStep';
import { FileStep } from './import/FileStep';
import { ResultStep } from './import/ResultStep';

const copy = messages.import;

/** From a file of the bank to the movements of an account, in three steps. */
export function ImportScreen() {
  const focusMain = useFocusMain();
  const [accounts, reload] = useAccounts();
  const [round, setRound] = useState(0);

  if (accounts === 'loading') {
    return <Loading />;
  }
  if (accounts === 'failed') {
    return <AccountsFailed heading={copy.title} onRetry={reload} />;
  }
  if (accounts.length === 0) {
    // The first run creates the account the file belongs to.
    return <Navigate to="/" replace />;
  }
  return (
    <Page heading={copy.title}>
      <Steps
        key={round}
        accounts={accounts}
        onAgain={() => {
          focusMain();
          setRound(round + 1);
        }}
      />
    </Page>
  );
}

function Steps({ accounts, onAgain }: { accounts: readonly Account[]; onAgain: () => void }) {
  const [read, setRead] = useState<{ statement: Statement; preview: ImportPreview }>();
  const [importing, setImporting] = useState(false);
  const [result, setResult] = useState<ImportResult>();

  if (result) {
    return <ResultStep result={result} onAgain={onAgain} />;
  }
  return (
    <>
      <FileStep
        accounts={accounts}
        done={read !== undefined}
        disabled={importing}
        onChange={() => setRead(undefined)}
        onRead={(statement, preview) => setRead({ statement, preview })}
      />
      {read && <ColumnsStep {...read} onImporting={setImporting} onImported={setResult} />}
    </>
  );
}
