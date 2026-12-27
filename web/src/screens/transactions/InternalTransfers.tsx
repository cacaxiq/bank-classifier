import { useId } from 'react';
import type { Summary } from '../../api/client';
import { CategoryMark } from '../../components/Category';
import { FilledText } from '../../components/FilledText';
import { Icon } from '../../components/Icon';
import { formatCount, formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';

const copy = messages.transactions.summary.internalTransfers;

/** Whether what was bought with a card is among the movements. */
export type CardPurchases = 'missing' | 'there';

/**
 * What is in no total, and why: her own money moving, and the bill of the
 * card, whose purchases are what counts.
 */
export function InternalTransfers({
  totals: { transaction_count, in_cents, out_cents },
  cardPurchases,
  older,
}: {
  totals: Summary['internal_transfers'];
  /** Undefined while it is not known. */
  cardPurchases: CardPurchases | undefined;
  /** Bills whose purchases were never imported: nothing is wrong, and she is told what is missing. */
  older: Summary['older_card_payments'];
}) {
  const id = useId();
  return (
    <section className="apart" aria-labelledby={id}>
      <h3 className="apart__heading" id={id}>
        <span className="category--internal_transfer">
          <CategoryMark kind="internal_transfer" />
        </span>
        {copy.heading}
      </h3>
      <dl className="apart__figures">
        <div>
          <dt>{copy.count}</dt>
          <dd>{formatCount(transaction_count)}</dd>
        </div>
        <div>
          <dt>
            <Icon name="in" />
            {copy.in}
          </dt>
          <dd>{formatMoney(in_cents)}</dd>
        </div>
        <div>
          <dt>
            <Icon name="out" />
            {copy.out}
          </dt>
          <dd>{formatMoney(out_cents)}</dd>
        </div>
      </dl>
      <div className="apart__why">
        <p>{copy.why}</p>
        {cardPurchases && <p>{cardPurchases === 'missing' ? copy.cardMissing : copy.cardThere}</p>}
        {older && (
          <p>
            <FilledText
              text={formatCounted(older.transaction_count, copy.older, {
                total: formatMoney(older.total_cents),
                date: formatDate(older.card_first_movement_date),
              })}
              values={{ card: <bdi>{older.card_account_name}</bdi> }}
            />
          </p>
        )}
      </div>
    </section>
  );
}
