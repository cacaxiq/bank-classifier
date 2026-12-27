import type { HeldBack } from '../../api/client';
import { FilledText } from '../../components/FilledText';
import { formatCounted } from '../../format';
import { messages } from '../../messages';

const copy = messages.rules.created;

/** After a rule was saved: what each older rule kept, one line for each. */
export function HeldBackLines({ heldBack }: { heldBack: readonly HeldBack[] }) {
  return heldBack.map(({ rule_id, text, category_name, transaction_count }) => (
    <p key={rule_id}>
      <FilledText
        text={formatCounted(transaction_count, copy.heldBack)}
        values={{ text: <bdi>{text}</bdi>, category: <bdi>{category_name}</bdi> }}
      />
    </p>
  ));
}
