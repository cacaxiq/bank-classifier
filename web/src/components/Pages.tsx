import { fillText, formatCount } from '../format';
import { messages } from '../messages';
import { Button } from './Button';

const copy = messages.pages;

/** Goes through a long list, page by page. Not shown when one page has it all. */
export function Pages({
  offset,
  limit,
  total,
  more = false,
  onChange,
}: {
  /** How many rows come before the page shown. */
  offset: number;
  limit: number;
  total: number;
  /** There is more to see than the numbers say: going on is always possible. */
  more?: boolean;
  onChange: (offset: number) => void;
}) {
  if (total <= limit && !more) {
    return null;
  }
  return (
    <nav className="pages" aria-label={copy.label}>
      <Button disabled={offset === 0} onClick={() => onChange(Math.max(0, offset - limit))}>
        {copy.previous}
      </Button>
      <p className="pages__position">
        {fillText(copy.position, {
          page: formatCount(Math.floor(offset / limit) + 1),
          pages: formatCount(Math.ceil(total / limit)),
        })}
      </p>
      <Button disabled={offset + limit >= total && !more} onClick={() => onChange(offset + limit)}>
        {copy.next}
      </Button>
    </nav>
  );
}
