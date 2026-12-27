import type { TransactionOrder, TransactionPage } from '../../api/client';
import { readPage } from '../pages';
import type { Limits } from './address';

/*
 * Going through a list that changes while she works on it (SP-018). A page is
 * read by its place, so a movement that passes to a page already shown would
 * be missed without a word. The page shown remembers every movement she has
 * met since the list started: after a change of hers, "Seguinte" goes to the
 * first one she has not.
 */

export const PAGE_SIZE = 50;
/** The most the application gives at once, and how many of those are read to know the whole list. */
const AT_ONCE = 200;
const READINGS = 5;

/**
 * Why she is taken back: to what her corrections put behind her, in the list
 * most repeated first or in another; to the first page, when the list is too
 * long to know the place; or to the first page because somebody else changed it.
 */
export type Reason = 'reordered' | 'changedHere' | 'longList' | 'changedElsewhere';

/** What tells one list from another: a change of any of them starts it again. */
export type ListKey = Limits & {
  /** Only the list of what has no category can be ordered. */
  order?: TransactionOrder;
};

/** A page of the walk, before it is known of which list. */
export type WalkedPage = TransactionPage & {
  /** The place of the first row in the list. */
  offset: number;
  /** Every movement shown since the list started. */
  met: ReadonlySet<string>;
  /** She changed something since the list started. */
  changed: boolean;
  /** Something not met yet is in the list, wherever it is: going on is possible. */
  more: boolean;
  /** Going on has to start at the first page. */
  restart?: Reason;
  /** She was taken back to this page. */
  takenBack?: Reason;
  /** A new object each time she goes to a page, and not when it is read again. */
  visit: object;
};
export type ShownPage = WalkedPage & ListKey & {
  /** How many of her changes had been made when it was asked for. */
  asOf: number;
};

/**
 * One thing she did: a movement that left the list by hand; movements that a
 * rule took; some that came back to it; or something that moves none of them,
 * or whose effect is not known yet.
 */
export type Change = { left: string } | 'taken' | 'returned' | 'other';

export type Read = (offset: number, limit: number) => Promise<TransactionPage>;
type Shown = WalkedPage & ListKey;

const pageAt = (read: Read, offset: number) => readPage((from) => read(from, PAGE_SIZE), offset, PAGE_SIZE);
const idsOf = ({ items }: Pick<TransactionPage, 'items'>) => items.map(({ id }) => id);

/** The first page of a list, from which nothing was met yet. */
function start(page: TransactionPage, takenBack?: Reason): WalkedPage {
  return { ...page, offset: 0, met: new Set(idsOf(page)), changed: false, more: false, takenBack, visit: {} };
}
export const startList = async (read: Read): Promise<WalkedPage> => start(await read(0, PAGE_SIZE));
const startAgain = async (read: Read, reason: Reason) => start(await read(0, PAGE_SIZE), reason);

/** Another page of the same list. */
const following = (shown: Shown, page: TransactionPage & { offset: number }): WalkedPage => ({
  ...page,
  met: new Set([...shown.met, ...idsOf(page)]),
  changed: shown.changed,
  more: shown.restart !== undefined,
  restart: shown.restart,
  visit: {},
});

/** With every movement, unless the list is too long. */
type Whole = TransactionPage;
async function wholeList(read: Read): Promise<{ total: number; whole?: Whole }> {
  const first = await read(0, AT_ONCE);
  const total = first.total_count;
  if (total > AT_ONCE * READINGS) {
    return { total };
  }
  const others = await Promise.all(
    Array.from({ length: Math.ceil(total / AT_ONCE) - 1 }, (_, index) => read((index + 1) * AT_ONCE, AT_ONCE)),
  );
  return { total, whole: { ...first, items: [first, ...others].flatMap(({ items }) => items) } };
}

/** The place of the last page, when the one asked for is past the end. */
const within = (offset: number, total: number) =>
  offset < total ? offset : Math.max(0, Math.floor((total - 1) / PAGE_SIZE) * PAGE_SIZE);

/** Where the page shown is now, and its rows that are still in the list. */
function settle(shown: Shown, { items }: Whole) {
  const places = new Map(items.map(({ id }, index) => [id, index]));
  const left = shown.items.flatMap(({ id }) => places.get(id) ?? []);
  if (left.length === 0) {
    return { offset: within(shown.offset, items.length), left };
  }
  const first = Math.min(...left);
  // By date the rows keep their order, so the page is where they are. In the
  // other order a correction can send them after what she has not met: that
  // does not make her go forward.
  return { offset: shown.order === 'most_repeated' ? Math.min(first, shown.offset) : first, left };
}

/** The page of a list known as a whole. */
function pageOf(shown: Shown, whole: Whole, offset: number, rows = whole.items.slice(offset, offset + PAGE_SIZE)) {
  const met = new Set([...shown.met, ...rows.map(({ id }) => id)]);
  return {
    ...whole,
    items: rows,
    offset,
    met,
    changed: true,
    more: whole.items.some(({ id }) => !met.has(id)),
  };
}

/** The first movement not met yet; undefined when there is none. */
function goToUnmet(shown: Shown, whole: Whole): WalkedPage | undefined {
  const unmet = whole.items.findIndex(({ id }) => !shown.met.has(id));
  if (unmet === -1) {
    return undefined;
  }
  const back = unmet < settle(shown, whole).offset;
  const reason: Reason = shown.order === 'most_repeated' ? 'reordered' : 'changedHere';
  return { ...pageOf(shown, whole, unmet), takenBack: back ? reason : undefined, visit: {} };
}

/** The page shown, read again: after a change of hers, or because the data may have changed. */
export async function readAgain(read: Read, shown: Shown, changes: readonly Change[]): Promise<WalkedPage> {
  const hers = changes.length > 0;
  if (!hers && !shown.changed) {
    const page = await pageAt(read, shown.offset);
    const same = page.total_count === shown.total_count;
    if (!same && page.offset === 0) {
      return { ...start(page), visit: shown.visit };
    }
    const restart = same ? shown.restart : 'changedElsewhere';
    return { ...following({ ...shown, restart }, page), visit: shown.visit };
  }
  const { total, whole } = await wholeList(read);
  const elsewhere = !hers && (total !== shown.total_count || shown.restart === 'changedElsewhere');
  if (!whole) {
    return readLongAgain(read, shown, changes, elsewhere);
  }
  const { offset, left } = settle(shown, whole);
  // Everything there is, in one page.
  if (total <= PAGE_SIZE && (offset > 0 || left.length < total)) {
    return { ...pageOf(shown, whole, 0), visit: offset > 0 ? {} : shown.visit };
  }
  const flag = elsewhere ? { restart: 'changedElsewhere' as const, more: true } : {};
  if (left.length === 0) {
    return { ...(goToUnmet(shown, whole) ?? { ...pageOf(shown, whole, offset), visit: {} }), ...flag };
  }
  // The rows stay in their places while she works on them.
  const inPlace = shown.order !== 'most_repeated' || left.every((place, index) => place === offset + index);
  const rows = inPlace ? undefined : left.map((place) => whole.items[place]!);
  return { ...pageOf(shown, whole, offset, rows), visit: shown.visit, ...flag };
}

/** The same in a list too long to know as a whole: when something could be missed, going on starts again. */
async function readLongAgain(read: Read, shown: Shown, changes: readonly Change[], elsewhere: boolean): Promise<WalkedPage> {
  const page = await pageAt(read, shown.offset);
  let rows = page.items;
  let missed = changes.includes('returned');
  if (shown.order === 'most_repeated') {
    // One correction moves its own set only; a rule can move any.
    const gone = new Set(changes.flatMap((change) => (typeof change === 'object' ? change.left : [])));
    const left = shown.items.filter(({ id }) => !gone.has(id));
    const known = !missed && !changes.includes('taken');
    const inPlace = page.offset === shown.offset && left.every(({ id }, index) => page.items[index]?.id === id);
    missed ||= !known || !inPlace;
    rows = known && !inPlace && left.length > 0 ? left : rows;
  } else {
    // By date nothing changes places: before a movement she has met there is nothing else.
    missed ||= page.items.length > 0 && !shown.met.has(page.items[0]!.id);
  }
  const before = shown.restart === 'changedElsewhere' ? undefined : shown.restart;
  const restart = elsewhere ? 'changedElsewhere' : (before ?? (missed ? 'longList' : undefined));
  return { ...following({ ...shown, restart }, { ...page, items: rows }), changed: true, visit: shown.visit };
}

/** The page shown, with the place it has now. What was read to know it was never on the screen. */
const asNow = (shown: Shown, read: WalkedPage): Shown => ({ ...shown, ...read, met: shown.met });

/** "Seguinte". */
export async function goOn(read: Read, shown: Shown, changes: readonly Change[]): Promise<WalkedPage> {
  const hers = changes.length > 0;
  if (!hers && shown.restart === 'changedElsewhere') {
    return startAgain(read, shown.restart);
  }
  if (!hers && !shown.changed) {
    return plainPage(read, shown, shown.offset + PAGE_SIZE);
  }
  const { total, whole } = await wholeList(read);
  if (!hers && total !== shown.total_count) {
    return startAgain(read, 'changedElsewhere');
  }
  if (!whole) {
    // Never from a page that was not read after the change: when this reading
    // fails she stays where she is.
    const now = hers ? asNow(shown, await readLongAgain(read, shown, changes, false)) : shown;
    if (now.restart) {
      return startAgain(read, now.restart);
    }
    // What came up to this page meanwhile was never on the screen: the next one begins there.
    const unmet = now.items.findIndex(({ id }) => !now.met.has(id));
    return following(now, await pageAt(read, now.offset + (unmet === -1 ? PAGE_SIZE : unmet)));
  }
  const offset = within(settle(shown, whole).offset + PAGE_SIZE, total);
  return goToUnmet(shown, whole) ?? { ...pageOf(shown, whole, offset), visit: {} };
}

/** "Anterior". */
export async function goBack(read: Read, shown: Shown, changes: readonly Change[]): Promise<WalkedPage> {
  const hers = changes.length > 0;
  if (!hers && shown.restart === 'changedElsewhere') {
    return startAgain(read, 'changedElsewhere');
  }
  const now = hers ? asNow(shown, await readAgain(read, shown, changes)) : shown;
  return plainPage(read, now, Math.max(0, now.offset - PAGE_SIZE));
}

/** The page at this place, unless somebody else changed the list. */
async function plainPage(read: Read, shown: Shown, offset: number): Promise<WalkedPage> {
  const page = await pageAt(read, offset);
  if (page.total_count !== shown.total_count) {
    return startAgain(read, 'changedElsewhere');
  }
  const next = following(shown, page);
  return { ...next, more: next.more || shown.more };
}
