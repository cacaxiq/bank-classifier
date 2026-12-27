import { useRef, useState, type KeyboardEvent } from 'react';
import type { Category, Transaction } from '../../api/client';
import { CategoryMark } from '../../components/Category';
import { Icon } from '../../components/Icon';
import { fillText } from '../../format';
import { messages } from '../../messages';

const copy = messages.transactions.category;

const KINDS = ['spending', 'income', 'internal_transfer', 'uncategorized'] as const;

/** A choice made in the open list comes long after the key that opened it. */
const SAME_KEY_MS = 100;

/**
 * The category of a movement, changed in its row. A choice in the list is
 * saved at once. With the list closed the browser changes the value at every
 * arrow or letter, so there it waits for Enter, or for leaving the field.
 */
export function CategorySelect({
  movement,
  categories,
  saving,
  onChoose,
}: {
  movement: Transaction;
  categories: readonly Category[];
  /** The category on its way to be saved. */
  saving: string | undefined;
  onChoose: (categoryId: string) => void;
}) {
  const lastKey = useRef(-Infinity);
  const [pending, setPending] = useState<string>();
  const busy = saving !== undefined;
  const value = saving ?? pending ?? movement.category_id;
  const kind = categories.find(({ id }) => id === value)?.kind ?? movement.category_kind;

  function choose(categoryId: string) {
    setPending(undefined);
    if (categoryId !== movement.category_id) {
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
      choose(event.key === 'Enter' ? pending : movement.category_id);
    }
  }

  return (
    <div className="pick">
      <div className={`pick__field category--${kind}`}>
        <CategoryMark kind={kind} />
        <select
          className="pick__control"
          data-movement={movement.id}
          aria-label={fillText(copy.of, { description: movement.description })}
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
          {KINDS.map((group) => (
            <optgroup key={group} label={copy.kinds[group]}>
              {categories
                .filter((category) => category.kind === group)
                .map(({ id, name }) => (
                  <option key={id} value={id}>
                    {name}
                  </option>
                ))}
            </optgroup>
          ))}
        </select>
        {busy ? <span className="spinner" aria-hidden="true" /> : <Icon name="chevron" />}
      </div>
      {pending !== undefined && (
        <p className="pick__note" role="status">
          {copy.pending}
        </p>
      )}
      {pending === undefined && !busy && movement.source === 'manual' && (
        <p className="pick__note">
          <Icon name="hand" />
          {copy.manual}
        </p>
      )}
    </div>
  );
}
