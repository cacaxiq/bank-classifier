import { messages } from '../messages';
import { Icon } from './Icon';

export type Direction = 'in' | 'out';

/**
 * An amount of money, already formatted by `src/format`. The direction is
 * told three times: by the minus sign, by the arrow and by a spoken word.
 */
export function Amount({ text, direction }: { text: string; direction: Direction }) {
  return (
    <span className={`amount amount--${direction}`}>
      <Icon name={direction} />
      <span className="visually-hidden">{messages.money[direction]}</span>
      <span>{text}</span>
    </span>
  );
}
