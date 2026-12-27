import { Button } from '../components/Button';
import { Welcome } from '../components/Page';
import { messages } from '../messages';
import { useAccountForm } from './accounts/useAccountForm';

const copy = messages.firstRun;

/** Before the first account: the invitation to create it. */
export function FirstRunScreen({ onCreated }: { onCreated: () => void }) {
  const { fields, busy, submit } = useAccountForm(onCreated);
  return (
    <Welcome heading={copy.title}>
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
