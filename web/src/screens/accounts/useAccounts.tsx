import { useCallback, useEffect, useRef, useState } from 'react';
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

  const shown = useRef(true);
  /** The numbers shown are old: replaced in place; if this reading fails, they stay. */
  const refresh = useCallback(() => {
    listAccounts().then(
      (list) => shown.current && setAccounts(list),
      () => {},
    );
  }, []);
  // An import that was left running ended.
  useEffect(() => {
    shown.current = true;
    const stopListening = onImportStored(refresh);
    return () => {
      shown.current = false;
      stopListening();
    };
  }, [refresh]);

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

  /** One that is gone: its row goes at once, and stays away if the new reading fails. */
  const remove = useCallback(
    (id: string) => {
      setAccounts((last) => (typeof last === 'string' ? last : last.filter((one) => one.id !== id)));
      refresh();
    },
    [refresh],
  );

  return [accounts, reload, add, remove] as const;
}

/** In place of a screen whose accounts could not be read. */
export function AccountsFailed({ heading, onRetry }: { heading: string; onRetry: () => void }) {
  return (
    <Page heading={heading}>
      <Failure onRetry={onRetry} />
    </Page>
  );
}
