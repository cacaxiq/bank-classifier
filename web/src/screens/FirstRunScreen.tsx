import { useRef, useState, type FormEvent } from 'react';
import { ApiFailure, createAccount } from '../api/client';
import { Button } from '../components/Button';
import { TextField } from '../components/Field';
import { Message } from '../components/Message';
import { Welcome } from '../components/Page';
import { messages } from '../messages';

const copy = messages.firstRun;

/** The limit of the contract, counted in characters as the back end does. */
const NAME_MAX_LENGTH = 80;

function nameProblem(name: string): string | undefined {
  const text = name.trim();
  if (text === '') {
    return copy.nameMissing;
  }
  return [...text].length > NAME_MAX_LENGTH ? copy.nameTooLong : undefined;
}

/** What a refusal says about the name; undefined when it is not about it. */
function refusedName(failure: unknown): string | undefined {
  switch (failure instanceof ApiFailure ? failure.code : undefined) {
    case 'name_taken':
      return copy.nameTaken;
    // The length was checked here: what is left is a name with nothing to
    // read in it, for example only accents.
    case 'validation_failed':
      return copy.nameMissing;
    default:
      return undefined;
  }
}

/** Before the first account: the invitation to create it. */
export function FirstRunScreen({ onCreated }: { onCreated: () => void }) {
  const field = useRef<HTMLInputElement>(null);
  const [name, setName] = useState('');
  const [nameError, setNameError] = useState<string>();
  const [failed, setFailed] = useState(false);
  const [busy, setBusy] = useState(false);

  function refuseName(problem: string) {
    setNameError(problem);
    field.current?.focus();
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    setFailed(false);
    const problem = nameProblem(name);
    if (problem) {
      refuseName(problem);
      return;
    }
    setNameError(undefined);
    setBusy(true);
    try {
      await createAccount({ name: name.trim(), type: 'checking' });
    } catch (failure) {
      setBusy(false);
      const refused = refusedName(failure);
      if (refused) {
        refuseName(refused);
      } else {
        setFailed(true);
      }
      return;
    }
    onCreated();
  }

  return (
    <Welcome heading={copy.title}>
      <p>{copy.lede}</p>
      <form className="form" noValidate onSubmit={submit}>
        <TextField
          ref={field}
          label={copy.name}
          hint={copy.nameHint}
          error={nameError}
          value={name}
          readOnly={busy}
          onChange={(event) => setName(event.target.value)}
        />
        <div className="fact">
          <span className="fact__label">{copy.type}</span>
          <span>{messages.accounts.types.checking}</span>
        </div>
        {failed && (
          <Message kind="danger">
            <p>{messages.errors.unexpected}</p>
          </Message>
        )}
        <Button type="submit" variant="primary" busy={busy} busyLabel={copy.submitting}>
          {copy.submit}
        </Button>
      </form>
    </Welcome>
  );
}
