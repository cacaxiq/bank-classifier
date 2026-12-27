import { useCallback, useEffect, useState } from 'react';
import { listAccounts, type Account } from '../api/client';
import { Button } from '../components/Button';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { useFocusMain } from '../components/Shell';
import { messages } from '../messages';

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
      <Message kind="danger">
        <p>{messages.errors.unexpected}</p>
      </Message>
      <div>
        <Button onClick={onRetry}>{messages.errors.retry}</Button>
      </div>
    </Page>
  );
}
