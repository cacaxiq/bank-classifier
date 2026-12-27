import { useRef, useState, type FormEvent } from 'react';
import { ApiFailure, createAccount, type Account, type AccountInput } from '../../api/client';
import { ChoiceField, TextField } from '../../components/Field';
import { Message } from '../../components/Message';
import { messages } from '../../messages';

const { form: copy, types } = messages.accounts;

/** The limit of the contract, counted in characters as the back end does. */
const NAME_MAX_LENGTH = 80;
const TYPES: readonly AccountInput['type'][] = ['checking', 'credit_card'];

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

/**
 * The name and the type of a new account, wherever it is created: in the
 * first run or in "Contas". The form and its button are of the screen.
 */
export function useAccountForm(onCreated: (account: Account) => void) {
  const field = useRef<HTMLInputElement>(null);
  const [name, setName] = useState('');
  const [type, setType] = useState<AccountInput['type']>('checking');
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
    let created: Account;
    try {
      created = await createAccount({ name: name.trim(), type });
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
    onCreated(created);
  }

  const fields = (
    <>
      <TextField
        ref={field}
        label={copy.name}
        hint={copy.nameHint[type]}
        error={nameError}
        value={name}
        readOnly={busy}
        onChange={(event) => setName(event.target.value)}
      />
      <ChoiceField
        label={copy.type}
        hint={copy.typeHint}
        options={TYPES.map((value) => ({ value, label: types[value] }))}
        value={type}
        disabled={busy}
        onChoose={setType}
      />
      {failed && (
        <Message kind="danger">
          <p>{messages.errors.unexpected}</p>
        </Message>
      )}
    </>
  );
  return { fields, field, busy, submit };
}
