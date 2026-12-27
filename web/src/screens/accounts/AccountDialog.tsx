import { useId } from 'react';
import type { Account } from '../../api/client';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { messages } from '../../messages';
import { useAccountForm } from './useAccountForm';

const copy = messages.accounts.form;

/** A new account, without leaving "Contas". Render it only while it is open. */
export function AccountDialog({
  onCreated,
  onCancel,
}: {
  onCreated: (account: Account) => void;
  onCancel: () => void;
}) {
  const form = useId();
  const { fields, field, busy, submit } = useAccountForm(onCreated);
  const cancel = () => {
    if (!busy) {
      onCancel();
    }
  };
  return (
    <Dialog
      title={copy.title}
      onClose={cancel}
      initialFocus={field}
      actions={
        <>
          <Button onClick={cancel} disabled={busy}>
            {messages.dialog.cancel}
          </Button>
          <Button type="submit" form={form} variant="primary" busy={busy} busyLabel={copy.submitting}>
            {copy.submit}
          </Button>
        </>
      }
    >
      <form id={form} className="dialog-form" noValidate onSubmit={submit}>
        {fields}
      </form>
    </Dialog>
  );
}
