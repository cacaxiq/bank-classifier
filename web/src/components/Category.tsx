import { Link } from 'react-router';

type Kind = 'spending' | 'income' | 'internal_transfer' | 'uncategorized';

/* A shape for each kind, so the colour is never the only difference. */
const MARKS: Record<Kind, string> = {
  spending: 'M6 1A5 5 0 1 1 6 11A5 5 0 1 1 6 1Z',
  income: 'M1.5 1.5H10.5V10.5H1.5Z',
  internal_transfer: 'M6 .8 11.2 6 6 11.2.8 6Z',
  uncategorized: 'M6 1A5 5 0 1 1 6 11A5 5 0 1 1 6 1Z',
};

/** The mark alone, for a place whose text is not ours to draw: a select. */
export function CategoryMark({ kind }: { kind: Kind }) {
  return (
    <svg className="category__mark" viewBox="0 0 12 12" aria-hidden="true" focusable="false">
      <path d={MARKS[kind]} strokeDasharray={kind === 'uncategorized' ? '2 2' : undefined} />
    </svg>
  );
}

/** The name of a category with the mark of its kind; with `to`, a link to its movements. */
export function Category({ name, kind, to }: { name: string; kind: Kind; to?: string }) {
  return (
    <span className={`category category--${kind}`}>
      <CategoryMark kind={kind} />
      {to === undefined ? <span>{name}</span> : <Link to={to}>{name}</Link>}
    </span>
  );
}
