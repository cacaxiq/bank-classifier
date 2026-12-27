import { useEffect, useRef, useState } from 'react';
import { Navigate, useLocation } from 'react-router';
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
  const [result, setResult] = useState<ImportResult>();

  function startAgain() {
    focusMain();
    setResult(undefined);
  }

  // "Importar" pressed in the menu while this screen is shown: the address is
  // the same, but it is another visit. With a result there is nothing to lose.
  const { key: visit } = useLocation();
  const lastVisit = useRef(visit);
  useEffect(() => {
    if (lastVisit.current !== visit) {
      lastVisit.current = visit;
      if (result) {
        startAgain();
      }
    }
  });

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
      {result ? (
        <ResultStep result={result} onAgain={startAgain} />
      ) : (
        <Steps accounts={accounts} onImported={setResult} />
      )}
    </Page>
  );
}

function Steps({
  accounts,
  onImported,
}: {
  accounts: readonly Account[];
  onImported: (result: ImportResult) => void;
}) {
  const [read, setRead] = useState<{ statement: Statement; preview: ImportPreview }>();
  const [importing, setImporting] = useState(false);

  return (
    <>
      <FileStep
        accounts={accounts}
        done={read !== undefined}
        disabled={importing}
        onChange={() => setRead(undefined)}
        onRead={(statement, preview) => setRead({ statement, preview })}
      />
      {read && <ColumnsStep {...read} onImporting={setImporting} onImported={onImported} />}
    </>
  );
}
