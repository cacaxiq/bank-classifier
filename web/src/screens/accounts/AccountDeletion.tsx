import { useCallback, useEffect, useRef } from 'react';
import { listAccounts, type Account } from '../../api/client';
import { Button } from '../../components/Button';
import { ConfirmDialog } from '../../components/Dialog';
import { FilledText } from '../../components/FilledText';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { useAnswer } from '../answer';

const copy = messages.accounts.deletion;

/**
 * Asks before an account goes. How many movements it has is read when the
 * question opens: another window can have changed it since the list was read.
 * Until it is known, only "Cancelar" can be pressed.
 */
export function AccountDeletion({
  account,
  state,
  onConfirm,
  onCancel,
  onGone,
}: {
  account: Account;
  state: 'busy' | 'failed' | undefined;
  onConfirm: () => void;
  onCancel: () => void;
  /** It was already deleted, somewhere else. */
  onGone: () => void;
}) {
  const accounts = useAnswer(useCallback(() => listAccounts(), []));
  const now = accounts.value?.find(({ id }) => id === account.id);
  const isGone = accounts.value !== undefined && now === undefined && state !== 'busy';
  const tell = useRef(onGone);
  useEffect(() => {
    tell.current = onGone;
  });
  useEffect(() => {
    if (isGone) {
      tell.current();
    }
  }, [isGone]);

  return (
    <ConfirmDialog
      title={<FilledText text={copy.title} values={{ name: <bdi>{account.name}</bdi> }} />}
      confirmLabel={copy.submit}
      busyLabel={copy.submitting}
      busy={state === 'busy'}
      waiting={!now}
      error={state === 'failed' ? copy.failed : undefined}
      onConfirm={onConfirm}
      onCancel={onCancel}
    >
      <p className="consequence" role="status">
        {now
          ? now.transaction_count === 0
            ? copy.removesNone
            : formatCounted(now.transaction_count, copy.removes)
          : accounts.failed
            ? copy.notCounted
            : copy.counting}
      </p>
      {accounts.failed && !now && (
        <div>
          <Button onClick={accounts.again}>{messages.errors.retry}</Button>
        </div>
      )}
      <p>{copy.keeps}</p>
      <p>{copy.final}</p>
    </ConfirmDialog>
  );
}
