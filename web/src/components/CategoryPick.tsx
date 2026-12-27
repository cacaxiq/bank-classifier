import { useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import type { Category } from '../api/client';
import { messages } from '../messages';
import { CategoryMark } from './Category';
import { CategoryOptions } from './CategoryOptions';
import { Icon } from './Icon';

/** A choice made in the open list comes long after the key that opened it. */
const SAME_KEY_MS = 100;

/**
 * The category of a row, chosen there. A choice in the open list counts at
 * once. With the list closed the browser changes the value at every arrow or
 * letter, so there it waits for Enter, or for leaving the field.
 */
export function CategoryPick({
  label,
  value: chosen,
  kind,
  categories,
  saving,
  none,
  children,
  onChoose,
  ...marks
}: {
  /** With the name of what it is the category of. */
  label: string;
  /** The category it has; empty for none. */
  value: string;
  /** Of that category, for when the list does not have it. */
  kind: Category['kind'];
  categories: readonly Category[];
  /** The one on its way to be saved. */
  saving?: string;
  /** What is read while there is none: an option that cannot be gone back to. */
  none?: string;
  /** Under the field, when nothing there waits for Enter. */
  children?: ReactNode;
  onChoose: (categoryId: string) => void;
} & Readonly<Record<`data-${string}`, string>>) {
  const lastKey = useRef(-Infinity);
  const [pending, setPending] = useState<string>();
  const busy = saving !== undefined;
  const value = saving ?? pending ?? chosen;
  const shownKind = categories.find(({ id }) => id === value)?.kind ?? kind;

  function choose(categoryId: string) {
    setPending(undefined);
    if (categoryId !== chosen) {
      onChoose(categoryId);
    }
  }
  function pressed(event: KeyboardEvent) {
    if (busy && event.key !== 'Tab') {
      event.preventDefault();
      return;
    }
    lastKey.current = performance.now();
    if (pending !== undefined && (event.key === 'Enter' || event.key === 'Escape')) {
      event.preventDefault();
      choose(event.key === 'Enter' ? pending : chosen);
    }
  }

  return (
    <div className="pick">
      <div className={`pick__field category--${shownKind}`}>
        <CategoryMark kind={shownKind} />
        <select
          {...marks}
          className="pick__control"
          aria-label={label}
          aria-busy={busy || undefined}
          value={value}
          onKeyDown={pressed}
          onKeyPress={() => (lastKey.current = performance.now())}
          onMouseDown={(event) => busy && event.preventDefault()}
          onChange={({ target }) => {
            if (busy) {
              return;
            }
            if (performance.now() - lastKey.current < SAME_KEY_MS) {
              setPending(target.value);
            } else {
              choose(target.value);
            }
          }}
          // Another window in front is not leaving the field.
          onBlur={() => pending !== undefined && document.hasFocus() && choose(pending)}
        >
          {none !== undefined && value === '' && <option value="">{none}</option>}
          <CategoryOptions categories={categories} />
        </select>
        {busy ? <span className="spinner" aria-hidden="true" /> : <Icon name="chevron" />}
      </div>
      {pending !== undefined ? (
        <p className="pick__note" role="status">
          {messages.transactions.category.pending}
        </p>
      ) : (
        children
      )}
    </div>
  );
}
