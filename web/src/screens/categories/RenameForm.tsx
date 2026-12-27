import { useEffect, useRef, useState, type FormEvent } from 'react';
import { changeCategory, type Category } from '../../api/client';
import { TextField } from '../../components/Field';
import { messages } from '../../messages';
import { isGone, nameProblem, refusedName } from './name';
import { focusInSight } from '../../components/focus';

const copy = messages.categories;

/**
 * The name of a category, written in its own row. Its buttons are in the
 * last cell and belong to it by the identifier of the form. Enter saves and
 * Escape gives up.
 */
export function RenameForm({
  id,
  category,
  busy,
  onBusy,
  onRenamed,
  onCancel,
  onGone,
}: {
  id: string;
  category: Category;
  busy: boolean;
  onBusy: (busy: boolean) => void;
  onRenamed: (category: Category) => void;
  onCancel: () => void;
  onGone: () => void;
}) {
  const field = useRef<HTMLInputElement>(null);
  const [name, setName] = useState(category.name);
  const [error, setError] = useState<string>();

  // To write another name, or to go to its end and correct it.
  useEffect(() => {
    focusInSight(field.current);
    field.current?.select();
  }, []);

  function refuse(problem: string) {
    setError(problem);
    focusInSight(field.current);
  }
  async function submit(event: FormEvent) {
    event.preventDefault();
    if (busy) {
      return;
    }
    const problem = nameProblem(name);
    if (problem) {
      refuse(problem);
      return;
    }
    if (name.trim() === category.name) {
      onCancel();
      return;
    }
    setError(undefined);
    onBusy(true);
    let renamed: Category;
    try {
      renamed = await changeCategory(category.id, { name: name.trim() });
    } catch (failure) {
      onBusy(false);
      if (isGone(failure)) {
        onGone();
      } else {
        refuse(refusedName(failure) ?? copy.rename.failed);
      }
      return;
    }
    onBusy(false);
    onRenamed(renamed);
  }

  return (
    <form id={id} className="rename" noValidate onSubmit={submit}>
      <TextField
        ref={field}
        label={copy.form.name}
        error={error}
        value={name}
        readOnly={busy}
        onChange={({ target }) => setName(target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Escape' && !busy) {
            onCancel();
          }
        }}
      />
    </form>
  );
}
