import type { TransactionOrder, TransactionPage } from '../../api/client';
import { readPage } from '../pages';

/*
 * Going through a list that changes while she works on it. A page is read by
 * its place, so a movement that passes to a page already shown would be missed
 * without a word. When that can have happened, "Seguinte" and "Anterior" go to
 * the first page and the screen says why.
 */

export const PAGE_SIZE = 50;
/** The most the application gives at once, and how many of those are read to know what is still in the list. */
const AT_ONCE = 200;
const READINGS = 5;

/** Why the list starts again: her corrections put it in another order, or changed it; or somebody else did. */
export type Reason = 'reordered' | 'changedHere' | 'changedElsewhere';

export type ShownPage = TransactionPage & {
  offset: number;
  categoryId?: string;
  /** Only the list of what has no category can be ordered. */
  order?: TransactionOrder;
  /** Going to another page has to start at the first. */
  restart?: Reason;
  /** This is the first page, shown in place of the one asked for. A new object each time. */
  restarted?: { reason: Reason };
};

/** What she changed in the list since the page shown was read. */
export type Changes = {
  /** Corrected by hand, so no longer in the list. */
  left: ReadonlySet<string>;
  /** How many a rule took. */
  taken: number;
  /** Some came back to it. */
  returned: boolean;
};
export const NO_CHANGES: Changes = { left: new Set(), taken: 0, returned: false };
const isSome = ({ left, taken, returned }: Changes) => left.size > 0 || taken > 0 || returned;

export type Read = (offset: number, limit: number) => Promise<TransactionPage>;

const pageAt = (read: Read, offset: number) => readPage((from) => read(from, PAGE_SIZE), offset, PAGE_SIZE);
const ownReason = ({ order }: ShownPage): Reason => (order === 'most_repeated' ? 'reordered' : 'changedHere');

async function firstPage(read: Read, reason: Reason): Promise<TransactionPage & Pick<ShownPage, 'offset' | 'restarted'>> {
  return { ...(await pageAt(read, 0)), restarted: { reason } };
}

/** The page she turns to, or the first one when something could be missed. */
export async function turnPage(read: Read, shown: ShownPage, changes: Changes, offset: number) {
  if (shown.restart || isSome(changes)) {
    return firstPage(read, shown.restart ?? ownReason(shown));
  }
  const page = await pageAt(read, offset);
  return page.total_count === shown.total_count ? page : firstPage(read, 'changedElsewhere');
}

/** Which of the movements shown are still in the list; undefined when it is too long to know. */
async function stillThere(read: Read, shown: ShownPage, total: number) {
  if (total > AT_ONCE * READINGS) {
    return undefined;
  }
  const readings = await Promise.all(
    Array.from({ length: Math.ceil(total / AT_ONCE) }, (_, index) => read(index * AT_ONCE, AT_ONCE)),
  );
  const ids = new Set(readings.flatMap(({ items }) => items.map(({ id }) => id)));
  return shown.items.filter(({ id }) => ids.has(id));
}

/** The page shown, read again after a change. */
export async function readAgain(read: Read, shown: ShownPage, changes: Changes) {
  const page = await pageAt(read, shown.offset);
  const expected = changes.returned || page.total_count === shown.total_count - changes.left.size - changes.taken;
  const reason = shown.restart ?? (expected ? ownReason(shown) : 'changedElsewhere');
  // Everything there is, in one page.
  if (page.offset === 0 && page.total_count <= PAGE_SIZE && shown.offset > 0) {
    return page;
  }

  if (shown.order !== 'most_repeated') {
    if (page.offset === 0) {
      return page;
    }
    const missed = !expected || changes.returned || (changes.taken > 0 && (await wentBack(read, shown, page, changes)));
    return missed || shown.restart ? { ...page, restart: reason } : page;
  }

  // A set that loses one can go after others: the whole order can change. The
  // rows stay in their places while she works on them.
  const left =
    changes.returned
      ? undefined
      : expected && changes.taken === 0
        ? shown.items.filter(({ id }) => !changes.left.has(id))
        : await stillThere(read, shown, page.total_count);
  const inPlace =
    page.offset === shown.offset && (left?.every(({ id }, index) => page.items[index]?.id === id) ?? true);
  if (page.offset === 0 && inPlace) {
    return page;
  }
  // Before this page nothing is known, except that one correction moves its own set only.
  const missed = shown.restart !== undefined || !inPlace || !expected || changes.taken > 0 || changes.returned;
  if (!left || inPlace) {
    return missed ? { ...page, restart: reason } : page;
  }
  if (left.length === 0) {
    return firstPage(read, reason);
  }
  return {
    ...page,
    offset: shown.offset,
    items: left,
    ...(left.length < page.total_count ? { restart: reason } : {}),
  };
}

/**
 * By date, whether a rule that took movements from the pages before made some
 * of this one pass to them.
 */
async function wentBack(read: Read, shown: ShownPage, page: TransactionPage & { offset: number }, { taken }: Changes) {
  const before = Math.min(taken, page.offset);
  if (before > AT_ONCE) {
    return true;
  }
  const ids = new Set(shown.items.map(({ id }) => id));
  const { items } = await read(page.offset - before, before);
  return items.some(({ id }) => ids.has(id)) || !page.items.some(({ id }) => ids.has(id));
}
