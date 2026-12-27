import type { Rule, RuleOutcome } from '../../api/client';
import { Message } from '../../components/Message';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { HeldBackLines } from './HeldBackLines';
import { LeftByHand } from './LeftByHand';
import { NamedRule } from './NamedRule';
import { heldBackCount } from './RulePreviewBlock';

const copy = messages.rules.saved;

/** What a rule written or changed in "Regras" did, what an older one kept, and what stays set by hand. */
export function RuleSavedMessage({
  outcome: { rule, changed_count, held_back, left_by_hand: left },
  before,
  onClose,
}: {
  outcome: RuleOutcome;
  /** The rule that changed, as it was; without it the rule is new. What stays by hand is in the category it had. */
  before?: Rule;
  onClose: () => void;
}) {
  const isNew = before === undefined;
  const some = held_back.length > 0;
  const nothing = isNew && !some ? messages.rules.created.nothingYet : copy.nothingChanged;
  return (
    <Message
      kind={some || left ? 'warning' : 'success'}
      title={<NamedRule text={changed_count === 0 ? nothing : formatCounted(changed_count, copy.changed)} rule={rule} />}
      onClose={onClose}
    >
      <HeldBackLines heldBack={held_back} />
      {some && <p>{formatCounted(heldBackCount(held_back), isNew ? copy.adviceNew : copy.adviceChanged)}</p>}
      {left && before && <LeftByHand left={left} of={before} />}
    </Message>
  );
}
