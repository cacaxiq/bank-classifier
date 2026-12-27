import { messages } from '../messages';
import { Icon } from './Icon';

export type Direction = 'in' | 'out';

/**
 * An amount of money, already formatted by `src/format`. The direction is
 * told three times: by the minus sign, by the arrow and by a word.
 */
export function Amount({
  text,
  direction,
  named = false,
}: {
  text: string;
  direction: Direction;
  /** The word is in sight too: where the sign is what she has to check. */
  named?: boolean;
}) {
  return (
    <span className={`amount amount--${direction}`}>
      <Icon name={direction} />
      {named ? (
        <span className="amount__word">{messages.money.named[direction]} </span>
      ) : (
        <span className="visually-hidden">{messages.money[direction]}</span>
      )}
      <span>{text}</span>
    </span>
  );
}
