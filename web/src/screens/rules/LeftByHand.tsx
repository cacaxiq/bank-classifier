import { useId } from 'react';
import { Link } from 'react-router';
import type { LeftByHand as Left } from '../../api/client';
import { FilledText } from '../../components/FilledText';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { movementsOf } from '../transactions/address';

const copy = messages.rules.left;

/** The category the rule had: where the movements still are. */
export type LeftIn = { category_id: string; category_name: string };

/**
 * The movements set by hand that stay where a rule had put them, after it
 * was changed, deleted or undone: how many, which, and the way to them.
 */
export function LeftByHand({
  left: { transaction_count: count, examples },
  of,
  others = false,
}: {
  left: Left;
  of: LeftIn;
  /** One of them was already spoken of: these are the others. */
  others?: boolean;
}) {
  const said = useId();
  const more = count - examples.reduce((sum, example) => sum + example.count, 0);
  const values = { category: <bdi>{of.category_name}</bdi> };
  return (
    <>
      {/* The way to them comes before their names: in sight when these are many. */}
      <p>
        <span id={said}>
          <FilledText text={formatCounted(count, others ? copy.others : copy.stay)} values={values} />
        </span>{' '}
        <Link to={movementsOf({ categoryId: of.category_id })}>
          <FilledText text={copy.see} values={values} />
        </Link>
      </p>
      <ul className="left" aria-labelledby={said}>
        {examples.map(({ description, count: times }) => (
          <li key={description}>
            <bdi className="clamped" title={description}>
              {description}
            </bdi>
            {times > 1 && <span className="note">{formatCounted(times, messages.rules.preview.times)}</span>}
          </li>
        ))}
        {more > 0 && <li className="note">{formatCounted(more, messages.rules.preview.more)}</li>}
      </ul>
    </>
  );
}
