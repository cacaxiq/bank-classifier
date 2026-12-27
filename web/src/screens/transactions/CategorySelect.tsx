import { useRef, useState, type KeyboardEvent } from 'react';
import type { Category, Transaction } from '../../api/client';
import { CategoryMark } from '../../components/Category';
import { CategoryOptions } from '../../components/CategoryOptions';
import { Icon } from '../../components/Icon';
import { fillText } from '../../format';
import { messages } from '../../messages';

const copy = messages.transactions.category;

/** A choice made in the open list comes long after the key that opened it. */
const SAME_KEY_MS = 100;

/**
 * The category of a movement, changed in its row. A choice in the list is
 * saved at once. With the list closed the browser changes the value at every
 * arrow or letter, so there it waits for Enter, or for leaving the field.
 * What was set by hand can be made a rule at any time.
 */
export function CategorySelect({
  movement,
  categories,
  saving,
  onChoose,
  onAskRule,
}: {
  movement: Transaction;
  categories: readonly Category[];
  /** The category on its way to be saved. */
  saving: string | undefined;
  onChoose: (categoryId: string) => void;
  /** She wants to be offered a rule with the category the movement already has. */
  onAskRule: () => void;
}) {
  const lastKey = useRef(-Infinity);
  const [pending, setPending] = useState<string>();
  const busy = saving !== undefined;
  const value = saving ?? pending ?? movement.category_id;
  // Without a category there is nothing she set, whatever the source.
  const byHand = movement.source === 'manual' && movement.category_kind !== 'uncategorized';
  const askingRule = byHand && saving === movement.category_id;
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
          <CategoryOptions categories={categories} />
        </select>
        {busy ? <span className="spinner" aria-hidden="true" /> : <Icon name="chevron" />}
      </div>
      {pending !== undefined && (
        <p className="pick__note" role="status">
          {copy.pending}
        </p>
      )}
      {pending === undefined && byHand && (!busy || askingRule) && (
        <div className="pick__note">
          <Icon name="hand" />
          <span>{copy.manual}</span>
          <button
            type="button"
            className="pick__rule"
            aria-label={fillText(copy.createRuleFrom, { description: movement.description })}
            aria-disabled={askingRule || undefined}
            onClick={() => !askingRule && onAskRule()}
          >
            {copy.createRule}
          </button>
        </div>
      )}
    </div>
  );
}
