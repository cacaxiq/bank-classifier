import { useEffect, useState } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { Button } from '../components/Button';
import { focusIsLost } from '../components/focus';
import { Message } from '../components/Message';
import { Welcome } from '../components/Page';
import { useFocusMain } from '../components/Shell';
import { messages } from '../messages';
import { useAccountForm } from './accounts/useAccountForm';
import { deletedBefore, HOME_PATH, startsAgain } from './deleted';

const copy = messages.firstRun;

/** Before the first account, or once there is none left: the invitation to create it. */
export function FirstRunScreen({ onCreated }: { onCreated: () => void }) {
  const { fields, busy, submit } = useAccountForm(onCreated);
  const navigate = useNavigate();
  const focusMain = useFocusMain();
  const { state } = useLocation();
  const [deleted, setDeleted] = useState(deletedBefore(state));
  const after = startsAgain(state);
  useEffect(() => {
    if (after) {
      // The browser keeps the visit: loaded again, the page would say it again.
      void navigate(HOME_PATH, { replace: true, state: null });
      if (focusIsLost()) {
        focusMain();
      }
    }
  }, [after, navigate, focusMain]);
  return (
    <Welcome heading={copy.title}>
      {deleted && (
        <Message kind="success" title={deleted.title} onClose={() => setDeleted(undefined)}>
          {deleted.text && <p>{deleted.text}</p>}
        </Message>
      )}
      <p>{copy.lede}</p>
      <form className="form" noValidate onSubmit={submit}>
        {fields}
        <Button type="submit" variant="primary" busy={busy} busyLabel={messages.accounts.form.submitting}>
          {messages.accounts.form.submit}
        </Button>
      </form>
    </Welcome>
  );
}
