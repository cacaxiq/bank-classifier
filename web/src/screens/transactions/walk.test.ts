import { expect, test } from 'vitest';
import type { Transaction, TransactionOrder } from '../../api/client';
import { NO_CHANGES, PAGE_SIZE, readAgain, turnPage, type Changes, type Read, type ShownPage } from './walk';

/** A list as the application keeps it: by date, or the largest set first and then by its text. */
function listOf(sizes: Record<string, number>, order: TransactionOrder) {
  const rows = Object.entries(sizes).flatMap(([place, size]) =>
    Array.from({ length: size }, (_, index) => ({ place, id: `${place}-${index}`, at: (index * 37 + place.charCodeAt(0) * 11) % 997 })),
  );
  let here = new Set(rows.map(({ id }) => id));
  const sorted = () => {
    const now = rows.filter(({ id }) => here.has(id));
    const size = (place: string) => now.filter((row) => row.place === place).length;
    const bySizes = new Map(Object.keys(sizes).map((place) => [place, size(place)]));
    return now.sort((one, other) =>
      order === 'newest'
        ? one.at - other.at || one.id.localeCompare(other.id)
        : bySizes.get(other.place)! - bySizes.get(one.place)! ||
          one.place.localeCompare(other.place) ||
          one.at - other.at ||
          one.id.localeCompare(other.id),
    );
  };
  const read: Read = async (offset, limit) => ({
    items: sorted().slice(offset, offset + limit) as unknown as Transaction[],
    total_count: here.size,
    sum_cents: 0,
  });
  return {
    read,
    left: () => [...here].sort(),
    take: (ids: readonly string[]) => (here = new Set([...here].filter((id) => !ids.includes(id)))),
    giveBack: (ids: readonly string[]) => (here = new Set([...here, ...ids])),
    of: (place: string) => rows.filter((row) => row.place === place && here.has(row.id)).map(({ id }) => id),
  };
}
/** The same numbers at every run. */
function numbers(seed: number) {
  let state = seed;
  return (below: number) => {
    state = (state * 1103515245 + 12345) % 2147483648;
    return Math.floor((state / 2147483648) * below);
  };
}
const idsOf = ({ items }: ShownPage) => items.map(({ id }) => id);

test.each(['most_repeated', 'newest'] as const)(
  '%s: whatever she corrects, and whatever rules take or give back, a walk to the end meets every movement',
  async (order) => {
    let restarts = 0;
    for (let seed = 1; seed <= 60; seed += 1) {
      const random = numbers(seed);
      const places = 'ABCDEFGH'.slice(0, 2 + random(7)).split('');
      const list = listOf(Object.fromEntries(places.map((place) => [place, 1 + random(90)])), order);
      const as = (page: Omit<ShownPage, 'order'>): ShownPage => ({ ...page, order });
      let page = as({ ...(await list.read(0, PAGE_SIZE)), offset: 0 });
      let met = new Set(idsOf(page));
      let taken: string[] = [];
      let changesLeft = 12;
      for (let steps = 0; ; steps += 1) {
        expect(steps, `seed ${seed} ends`).toBeLessThan(200);
        // Some changes on this page, each one read again, or not in time.
        while (changesLeft > 0 && page.items.length > 0 && random(3) > 0) {
          changesLeft -= 1;
          let changes: Changes = NO_CHANGES;
          const id = idsOf(page)[random(page.items.length)]!;
          const what = random(5);
          if (what < 3) {
            list.take([id]);
            changes = { ...NO_CHANGES, left: new Set([id]) };
          } else if (what === 3) {
            taken = list.of(id.slice(0, 1)).filter(() => random(4) > 0);
            list.take(taken);
            changes = { ...NO_CHANGES, taken: taken.length };
          } else if (taken.length > 0) {
            list.giveBack(taken);
            taken = [];
            changes = { ...NO_CHANGES, returned: true };
          }
          if (random(6) === 0) {
            page = as(await turnPage(list.read, page, changes, page.offset + PAGE_SIZE));
          } else {
            page = as(await readAgain(list.read, page, changes));
          }
          met = new Set(page.restarted ? idsOf(page) : [...met, ...idsOf(page)]);
        }
        const isLast = page.offset + PAGE_SIZE >= page.total_count;
        if (isLast && !page.restart) {
          break;
        }
        page = as(await turnPage(list.read, page, NO_CHANGES, page.offset + PAGE_SIZE));
        restarts += page.restarted ? 1 : 0;
        met = new Set(page.restarted ? idsOf(page) : [...met, ...idsOf(page)]);
      }
      const missed = list.left().filter((id) => !met.has(id));
      expect(missed, `seed ${seed}`).toEqual([]);
    }
    expect(restarts).toBeGreaterThan(0);
  },
);

test('a list too long to know what is left in it is read again, and starts at the first page', async () => {
  const list = listOf({ A: 700, B: 700 }, 'most_repeated');
  const page: ShownPage = { ...(await list.read(700, PAGE_SIZE)), offset: 700, order: 'most_repeated' };
  const taken = list.of('B').slice(0, 5);
  list.take(taken);
  const next = await readAgain(list.read, page, { ...NO_CHANGES, taken: 5 });
  expect(next).toMatchObject({ offset: 700, total_count: 1395, restart: 'reordered' });
  expect(next.items).toHaveLength(PAGE_SIZE);
});
