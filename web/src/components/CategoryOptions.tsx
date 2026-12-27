import type { Category } from '../api/client';
import { messages } from '../messages';

const copy = messages.transactions.category;

const KINDS = ['spending', 'income', 'internal_transfer', 'uncategorized'] as const;

/** The options of a select of categories, in a group for each kind. */
export function CategoryOptions({ categories }: { categories: readonly Category[] }) {
  return KINDS.map((group) => {
    const ofKind = categories.filter(({ kind }) => kind === group);
    return (
      ofKind.length > 0 && (
        <optgroup key={group} label={copy.kinds[group]}>
          {ofKind.map(({ id, name }) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </optgroup>
      )
    );
  });
}
