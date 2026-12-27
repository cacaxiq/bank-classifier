import { useCallback, useEffect, useState } from 'react';
import { listAccounts, onImportStored, type Account } from '../api/client';
import { Failure } from '../components/Failure';
import { Page } from '../components/Page';
import { useFocusMain } from '../components/Shell';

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

  return [accounts, reload] as const;
}

/** In place of a screen whose accounts could not be read. */
export function AccountsFailed({ heading, onRetry }: { heading: string; onRetry: () => void }) {
  return (
    <Page heading={heading}>
      <Failure onRetry={onRetry} />
    </Page>
  );
}
