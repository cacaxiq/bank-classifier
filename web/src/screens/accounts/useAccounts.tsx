import { useCallback, useEffect, useState } from 'react';
import { listAccounts, onImportStored, type Account } from '../../api/client';
import { Failure } from '../../components/Failure';
import { Page } from '../../components/Page';
import { useFocusMain } from '../../components/Shell';

/** The order of the application: by name. */
const byName = (one: Account, other: Account) => one.name.localeCompare(other.name, 'pt');

/** The person's accounts, for a screen that starts from them. */
export function useAccounts() {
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

  // An import that was left running ended: the numbers shown are old. They are
  // replaced in place; if this reading fails, they stay.
  useEffect(() => {
    let current = true;
    const stopListening = onImportStored(() => {
      listAccounts().then(
        (list) => current && setAccounts(list),
        () => {},
      );
    });
    return () => {
      current = false;
      stopListening();
    };
  }, []);

  /** What had the focus is about to go away with its screen. */
  const reload = useCallback(() => {
    focusMain();
    setAccounts('loading');
  }, [focusMain]);

  /** One just created: it is there at once, without reading the others again. */
  const add = useCallback(
    (created: Account) =>
      setAccounts((last) => (typeof last === 'string' ? 'loading' : [...last, created].sort(byName))),
    [],
  );

  return [accounts, reload, add] as const;
}

/** In place of a screen whose accounts could not be read. */
export function AccountsFailed({ heading, onRetry }: { heading: string; onRetry: () => void }) {
  return (
    <Page heading={heading}>
      <Failure onRetry={onRetry} />
    </Page>
  );
}
