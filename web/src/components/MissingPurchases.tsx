import type { Summary } from '../api/client';
import { fillText, formatCounted, formatDate, formatMoney } from '../format';
import { messages } from '../messages';
import { FilledText } from './FilledText';

const { older, olderAnyCard, whyOlder } = messages.transactions.summary.internalTransfers;

/**
 * Card payments whose purchases are not here: the spending of that time is
 * lower than it was. The card is named only when the application is sure of
 * it. One sentence; what it means and what to do are one press away. Nothing
 * at all without such payments.
 */
export function MissingPurchases({ payments }: { payments: Summary['older_card_payments'] }) {
  if (!payments) {
    return null;
  }
  const { transaction_count: count, total_cents, card_account_name: card, card_first_movement_date: first } = payments;
  const named = card !== undefined && first !== undefined;
  const date = named ? formatDate(first) : '';
  return (
    <div className="missing">
      <p>{formatCounted(count, named ? older : olderAnyCard, { total: formatMoney(total_cents), date })}</p>
      <details>
        <summary>{whyOlder.question}</summary>
        <p>
          {named ? (
            <FilledText text={fillText(whyOlder.card, { date })} values={{ card: <bdi>{card}</bdi> }} />
          ) : (
            whyOlder.anyCard
          )}
        </p>
      </details>
    </div>
  );
}
