import type { Category, Transaction } from '../../api/client';
import { CategoryPick } from '../../components/CategoryPick';
import { Icon } from '../../components/Icon';
import { fillText } from '../../format';
import { messages } from '../../messages';

const copy = messages.transactions.category;

/**
 * The category of a movement, changed in its row. What was set by hand can be
 * made a rule at any time.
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
  // Without a category there is nothing she set, whatever the source.
  const byHand = movement.source === 'manual' && movement.category_kind !== 'uncategorized';
  const askingRule = byHand && saving === movement.category_id;
  return (
    <CategoryPick
      data-movement={movement.id}
      label={fillText(copy.of, { description: movement.description })}
      value={movement.category_id}
      kind={movement.category_kind}
      categories={categories}
      saving={saving}
      onChoose={onChoose}
    >
      {byHand && (saving === undefined || askingRule) && (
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
    </CategoryPick>
  );
}
