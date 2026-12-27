import { useId, useRef, useState, type FormEvent } from 'react';
import { createCategory, type Category } from '../../api/client';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { CheckboxField, ChoiceField, TextField } from '../../components/Field';
import { Message } from '../../components/Message';
import { messages } from '../../messages';
import { KINDS, nameProblem, refusedName, type Kind } from './name';

const { form: copy, kinds } = messages.categories;

/** A new category. Render it only while it is open. */
export function CategoryDialog({
  onCreated,
  onCancel,
}: {
  onCreated: (category: Category) => void;
  onCancel: () => void;
}) {
  const form = useId();
  const field = useRef<HTMLInputElement>(null);
  const [name, setName] = useState('');
  const [kind, setKind] = useState<Kind>('spending');
  const [fixed, setFixed] = useState(false);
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
    let created: Category;
    try {
      created = await createCategory({
        name: name.trim(),
        kind,
        // Ticked before another kind was chosen, it is no longer in sight.
        fixed_commitment: kind === 'spending' && fixed,
      });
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
        <TextField
          ref={field}
          label={copy.name}
          hint={copy.nameHint}
          error={nameError}
          value={name}
          readOnly={busy}
          onChange={({ target }) => setName(target.value)}
        />
        <div className="choice-long">
          <ChoiceField
            label={copy.kind}
            hint={copy.kindHint}
            options={KINDS.map((value) => ({ value, label: kinds[value] }))}
            value={kind}
            disabled={busy}
            onChoose={setKind}
          />
        </div>
        {kind === 'spending' && (
          <div className="fixed-choice">
            <CheckboxField
              label={copy.fixed}
              describedBy={`${form}-fixed`}
              checked={fixed}
              disabled={busy}
              onChange={({ target }) => setFixed(target.checked)}
            />
            <p id={`${form}-fixed`} className="field__hint">
              {copy.fixedHint}
            </p>
          </div>
        )}
        {failed && (
          <Message kind="danger">
            <p>{copy.failed}</p>
          </Message>
        )}
      </form>
    </Dialog>
  );
}
