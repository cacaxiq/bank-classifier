import { useEffect, useRef, useState } from 'react';
import { Navigate, useLocation, useSearchParams } from 'react-router';
import type { Account, ImportPreview, ImportResult, Statement } from '../api/client';
import { Loading } from '../components/Loading';
import { Page } from '../components/Page';
import { useFocusMain } from '../components/Shell';
import { messages } from '../messages';
import { AccountsFailed, useAccounts } from './accounts/useAccounts';
import { ColumnsStep } from './import/ColumnsStep';
import { FileStep } from './import/FileStep';
import { RememberedStep } from './import/RememberedStep';
import { ResultStep } from './import/ResultStep';
import { ACCOUNT_PARAMETER } from './transactions/address';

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
    // Its heading at once: who goes back to it knows where she is.
    return (
      <Page heading={copy.title}>
        <Loading />
      </Page>
    );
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
  const [address] = useSearchParams();
  const [importing, setImporting] = useState(false);
  /** She wants to choose the columns, though the account remembers them. */
  const [remapping, setRemapping] = useState<{ importConfirmed: string | undefined }>();
  const remembered = read && !read.preview.layout_changed ? read.preview.remembered_mapping : undefined;
  const account = accounts.find(({ id }) => id === read?.statement.accountId);

  return (
    <>
      <FileStep
        accounts={accounts}
        accountId={address.get(ACCOUNT_PARAMETER) ?? undefined}
        done={read !== undefined}
        disabled={importing}
        onChange={() => setRead(undefined)}
        onRead={(statement, preview) => {
          setRemapping(undefined);
          setRead({ statement, preview });
        }}
      />
      {read && account && remembered && !remapping && (
        <RememberedStep
          {...read}
          account={account}
          mapping={remembered}
          onRemap={(importConfirmed) => setRemapping({ importConfirmed })}
          onImporting={setImporting}
          onImported={onImported}
        />
      )}
      {read && account && (!remembered || remapping) && (
        <ColumnsStep
          {...read}
          account={account}
          importConfirmed={remapping?.importConfirmed}
          onImporting={setImporting}
          onImported={onImported}
        />
      )}
    </>
  );
}
