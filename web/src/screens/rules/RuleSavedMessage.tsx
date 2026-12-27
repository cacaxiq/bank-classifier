import type { RuleOutcome } from '../../api/client';
import { Message } from '../../components/Message';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { HeldBackLines } from './HeldBackLines';
import { NamedRule } from './NamedRule';
import { heldBackCount } from './RulePreviewBlock';

const copy = messages.rules.saved;

/** What a rule written or changed in "Regras" did, and what an older one kept. */
export function RuleSavedMessage({
  outcome: { rule, changed_count, held_back },
  isNew,
  onClose,
}: {
  outcome: RuleOutcome;
  isNew: boolean;
  onClose: () => void;
}) {
  const some = held_back.length > 0;
  const nothing = isNew && !some ? messages.rules.created.nothingYet : copy.nothingChanged;
  return (
    <Message
      kind={some ? 'warning' : 'success'}
      title={<NamedRule text={changed_count === 0 ? nothing : formatCounted(changed_count, copy.changed)} rule={rule} />}
      onClose={onClose}
    >
      <HeldBackLines heldBack={held_back} />
      {some && <p>{formatCounted(heldBackCount(held_back), isNew ? copy.adviceNew : copy.adviceChanged)}</p>}
    </Message>
  );
}
