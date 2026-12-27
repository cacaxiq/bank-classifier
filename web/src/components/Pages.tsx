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
  /** How many rows come before the page shown: not always a multiple of `limit`. */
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
  // The pages are counted from the place shown, which can be any.
  const before = Math.ceil(offset / limit);
  const pages = Math.max(before + 1, before + Math.ceil((total - offset) / limit));
  return (
    <nav className="pages" aria-label={copy.label}>
      <Button disabled={offset === 0} onClick={() => onChange(Math.max(0, offset - limit))}>
        {copy.previous}
      </Button>
      <p className="pages__position">
        {fillText(copy.position, {
          page: formatCount(before + 1),
          pages: formatCount(pages),
        })}
      </p>
      <Button disabled={offset + limit >= total && !more} onClick={() => onChange(offset + limit)}>
        {copy.next}
      </Button>
    </nav>
  );
}
