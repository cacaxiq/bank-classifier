import type { RuleOutcome } from '../../api/client';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { heldBackCount } from './RulePreviewBlock';

const copy = messages.rules.created;

/**
 * What a rule did and, when older rules kept some movements, which ones and
 * what to do about it. Only the person closes it.
 */
export function RuleCreatedMessage({
  outcome: { changed_count, held_back },
  onClose,
}: {
  outcome: Pick<RuleOutcome, 'changed_count' | 'held_back'>;
  onClose: () => void;
}) {
  const some = held_back.length > 0;
  // "0 movimentos" would sound like a failure, and the rule is there.
  const nothing = some ? copy.nothingChanged : copy.nothingYet;
  return (
    <Message
      kind={some ? 'warning' : 'success'}
      title={changed_count === 0 ? nothing : formatCounted(changed_count, copy.changed)}
      onClose={onClose}
    >
      {held_back.map(({ rule_id, text, category_name, transaction_count }) => (
        <p key={rule_id}>
          <FilledText
            text={formatCounted(transaction_count, copy.heldBack)}
            values={{ text: <bdi>{text}</bdi>, category: <bdi>{category_name}</bdi> }}
          />
        </p>
      ))}
      {some && <p>{formatCounted(heldBackCount(held_back), copy.advice)}</p>}
    </Message>
  );
}
