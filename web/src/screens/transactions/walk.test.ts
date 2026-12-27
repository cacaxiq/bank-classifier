import { describe, expect, test } from 'vitest';
import type { Transaction, TransactionOrder } from '../../api/client';
import {
  goBack,
  goOn,
  PAGE_SIZE,
  readAgain,
  startList,
  type Change,
  type Read,
  type ShownPage,
  type WalkedPage,
} from './walk';

/** A list as the application keeps it: by date, or the largest set first and then by its text. */
function listOf(sizes: Record<string, number>, order: TransactionOrder) {
  const rows = Object.entries(sizes).flatMap(([place, size]) =>
    Array.from({ length: size }, (_, index) => ({ place, id: `${place}-${index}`, at: (index * 37 + place.charCodeAt(0) * 11) % 997 })),
  );
  let here = new Set(rows.map(({ id }) => id));
  // In order once, and only filtered afterwards: the random walks ask for it thousands of times.
  const byDate = [...rows].sort((one, other) => one.at - other.at || one.id.localeCompare(other.id));
  const byPlace = Object.keys(sizes)
    .sort((one, other) => one.localeCompare(other))
    .map((place) => byDate.filter((row) => row.place === place));
  const isHere = ({ id }: { id: string }) => here.has(id);
  const sorted = () =>
    order === 'newest'
      ? byDate.filter(isHere)
      : byPlace
          .map((those) => those.filter(isHere))
          // Places of the same size stay in the order of their names.
          .sort((one, other) => other.length - one.length)
          .flat();
  let now: ReturnType<typeof sorted> | undefined;
  const current = () => (now ??= sorted());
  const put = (ids: Set<string>) => {
    here = ids;
    now = undefined;
  };
  let failing = false;
  const read: Read = async (offset, limit) => {
    if (failing) throw new Error('no answer');
    return page(offset, limit);
  };
  const page = (offset: number, limit: number) => ({
    items: current().slice(offset, offset + limit) as unknown as Transaction[],
    total_count: here.size,
    sum_cents: 0,
  });
  return {
    read,
    fail: (whether: boolean) => (failing = whether),
    ids: () => current().map(({ id }) => id),
    take: (ids: readonly string[]) => put(new Set([...here].filter((id) => !ids.includes(id)))),
    giveBack: (ids: readonly string[]) => put(new Set([...here, ...ids])),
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
const where = ({ offset, takenBack }: WalkedPage) => ({ offset, takenBack });
const idsOf = ({ items }: { items: readonly { id: string }[] }) => items.map(({ id }) => id);

/** The screen, without what it draws: the page shown and what she changed since it was asked for. */
async function walkOver(list: ReturnType<typeof listOf>, order: TransactionOrder) {
  let changes: Change[] = [];
  let page: ShownPage = { ...(await startList(list.read)), order, asOf: 0 };
  const show = (next: WalkedPage) => {
    page = { ...next, order, asOf: 0 };
    changes = [];
    return page;
  };
  return {
    page: () => page,
    change: (what: Change) => void changes.push(what),
    readAgain: async () => show(await readAgain(list.read, page, changes)),
    next: async () => show(await goOn(list.read, page, changes)),
    previous: async () => show(await goBack(list.read, page, changes)),
    canGoOn: () => page.more || page.offset + PAGE_SIZE < page.total_count,
  };
}
type List = ReturnType<typeof listOf>;
type Walk = Awaited<ReturnType<typeof walkOver>>;
const correct = (list: List, walk: Walk, id: string) => {
  list.take([id]);
  walk.change({ left: id });
};
const ruleTakes = (list: List, walk: Walk, ids: readonly string[]) => {
  list.take(ids);
  walk.change('taken');
};

describe.each(['most_repeated', 'newest'] as const)('%s', (order) => {
  test.each([
    // A list of at most 720 is known as a whole; one of more than 1 000 is not.
    ['3 000 random walks', { first: 1, seeds: 3000, places: 2, smallest: 1, spread: 90, lateOneIn: 6 }],
    ['400 random walks over 1 000 movements, one reading in three late or failed', { first: 2401, seeds: 400, places: 6, smallest: 180, spread: 120, lateOneIn: 3 }],
  ])('SP-018/TC-2: %s meet every movement, and go back only to one not met', async (_what, { first, seeds, places: fewest, smallest, spread, lateOneIn }) => {
    let back = 0;
    for (let seed = first; seed < first + seeds; seed += 1) {
      const random = numbers(seed);
      const places = 'ABCDEFGH'.slice(0, fewest + random(9 - fewest)).split('');
      const list = listOf(Object.fromEntries(places.map((place) => [place, smallest + random(spread)])), order);
      const walk = await walkOver(list, order);
      // Kept here and not by the module under test.
      const met = new Set(idsOf(walk.page()));
      const show = () => idsOf(walk.page()).forEach((id) => met.add(id));
      let taken: string[] = [];
      let changesLeft = 12;
      const change = () => {
        const shown = idsOf(walk.page());
        const id = shown[random(shown.length)]!;
        const what = random(6);
        if (what < 3) {
          correct(list, walk, id);
        } else if (what === 3) {
          taken = list.of(id.slice(0, 1)).filter(() => random(4) > 0);
          ruleTakes(list, walk, taken);
        } else if (what === 4 && taken.length > 0) {
          // The rule undone, or only one movement given back.
          list.giveBack(random(2) === 0 ? taken : taken.slice(0, 1));
          taken = [];
          walk.change('returned');
        }
      };
      const go = async (turn: 'next' | 'previous') => {
        const [ids, before] = [list.ids(), walk.page()];
        const onThePage = new Set(idsOf(before));
        const first = ids.findIndex((id) => onThePage.has(id));
        const top = first === -1 ? before.offset : first;
        const { takenBack } = await walk[turn]();
        if (takenBack) {
          back += 1;
          expect(turn, `seed ${seed}`).toBe('next');
          if (takenBack === 'longList') {
            // The place is not known: it is the first page, with the reason.
            expect(ids.length, `seed ${seed}`).toBeGreaterThan(1000);
            expect(walk.page().offset, `seed ${seed}`).toBe(0);
            show();
            return;
          }
          expect(takenBack, `seed ${seed}`).toBe(order === 'newest' ? 'changedHere' : 'reordered');
          expect(ids.slice(0, top).some((id) => !met.has(id)), `seed ${seed}: something not met was behind`).toBe(true);
        }
        show();
      };
      for (let steps = 0; ; steps += 1) {
        if (steps === 600) expect.fail(`seed ${seed} does not end`);
        while (changesLeft > 0 && walk.page().items.length > 0 && random(3) > 0) {
          changesLeft -= 1;
          change();
          // The new reading is late, or failed, some of the times.
          if (random(lateOneIn) > 0) {
            await walk.readAgain();
            show();
          }
        }
        if (!walk.canGoOn() || walk.page().items.length === 0) {
          // She ends with the list read, not with a reading that failed.
          await walk.readAgain();
          show();
          if (!walk.canGoOn() && (changesLeft === 0 || walk.page().items.length === 0)) break;
          if (!walk.canGoOn()) continue;
        }
        await go(changesLeft > 0 && random(6) === 0 ? 'previous' : 'next');
      }
      expect(list.ids().filter((id) => !met.has(id)), `seed ${seed}`).toEqual([]);
    }
    expect(back).toBeGreaterThan(0);
  }, 60_000);
});

test.each([
  ['five places', { A: 90, B: 55, C: 45, D: 30, E: 25 }, 5],
  // Every correction puts its place after all the others: the hardest order there is.
  ['places of the same size', { A: 60, B: 60, C: 60, D: 60 }, 8],
])('SP-018/TC-1: one correction on each page, most repeated first, %s: always forward', async (_what, sizes, most) => {
  const list = listOf(sizes, 'most_repeated');
  const walk = await walkOver(list, 'most_repeated');
  const met = new Set<string>();
  let turns = 0;
  for (; ; turns += 1) {
    const before = idsOf(walk.page());
    before.forEach((id) => met.add(id));
    correct(list, walk, before[0]!);
    const after = idsOf(await walk.readAgain());
    // The others stay in their places.
    expect(after.slice(0, before.length - 1)).toEqual(before.slice(1));
    after.forEach((id) => met.add(id));
    if (list.ids().every((id) => met.has(id))) break;
    const next = await walk.next();
    expect(next.takenBack).toBeUndefined();
    expect(idsOf(next).some((id) => !met.has(id))).toBe(true);
  }
  expect(turns).toBeGreaterThanOrEqual(4);
  expect(turns).toBeLessThanOrEqual(most);
});

test.each([30, 70, 100])(
  'SP-018/TC-3: by date, a rule on page 3 that takes %i movements already met: nothing is shown again',
  async (count) => {
    const list = listOf({ A: 300 }, 'newest');
    const walk = await walkOver(list, 'newest');
    await walk.next();
    await walk.next();
    const ids = list.ids();
    const page = idsOf(walk.page());
    ruleTakes(list, walk, ids.slice(0, count));
    const again = await walk.readAgain();
    // The rows are where they were, wherever that is in the list now.
    expect(idsOf(again)).toEqual(page);
    expect(again.offset).toBe(100 - count);
    const next = await walk.next();
    expect(idsOf(next)).toEqual(ids.slice(150, 200));
    expect(next.takenBack).toBeUndefined();
    expect(idsOf(await walk.previous())).toEqual(page);
  },
);

test('SP-018 Behavior 1: what an undone rule brings back behind her is where she goes, and she is told', async () => {
  const list = listOf({ A: 300 }, 'newest');
  const walk = await walkOver(list, 'newest');
  const [ids, late] = [list.ids(), list.ids().slice(60, 80)];
  ruleTakes(list, walk, late);
  await walk.readAgain();
  await walk.next();
  await walk.next();
  list.giveBack(late);
  walk.change('returned');
  expect(idsOf(await walk.readAgain())).toEqual(ids.slice(120, 170));
  const next = await walk.next();
  expect(next).toMatchObject({ offset: 60, takenBack: 'changedHere' });
  expect(idsOf(await walk.next())[0]).toBe(ids[170]);
});

test('SP-018 Behavior 2: a change by somebody else starts the list again, unless she changed something too', async () => {
  for (const hers of [false, true]) {
    for (const turn of ['next', 'previous'] as const) {
      const list = listOf({ A: 200 }, 'newest');
      const walk = await walkOver(list, 'newest');
      await walk.next();
      list.take(list.ids().slice(0, 20));
      if (hers) walk.change('other');
      expect(where(await walk[turn]())).toEqual(
        hers ? { takenBack: undefined, offset: turn === 'next' ? 80 : 0 } : { takenBack: 'changedElsewhere', offset: 0 },
      );
    }
  }
});

test('SP-018 Behavior 2: read again after a change by somebody else, the page says so when she goes on', async () => {
  const list = listOf({ A: 200 }, 'newest');
  const walk = await walkOver(list, 'newest');
  await walk.next();
  list.take(list.ids().slice(0, 20));
  expect((await walk.readAgain()).takenBack).toBeUndefined();
  expect((await walk.next()).takenBack).toBe('changedElsewhere');
  // On the first page the list has just started: there is nothing to say.
  list.take(list.ids().slice(0, 20));
  await walk.readAgain();
  expect(where(await walk.next())).toEqual({ takenBack: undefined, offset: 50 });
});

test('SP-018 Behavior 1: the place is found with at most 1 000 movements, 200 at a time', async () => {
  const list = listOf({ A: 500, B: 501 }, 'newest');
  const readings: number[][] = [];
  const read: Read = (offset, limit) => {
    readings.push([offset, limit]);
    return list.read(offset, limit);
  };
  const first = await startList(read);
  list.take([first.items[0]!.id]);
  readings.length = 0;
  await readAgain(read, first, [{ left: first.items[0]!.id }]);
  expect(readings).toEqual([0, 200, 400, 600, 800].map((offset) => [offset, 200]));
});

describe('SP-018 Behavior 1: a list of more than 1 000', () => {
  const at = async (order: TransactionOrder, pages: number) => {
    const list = listOf({ A: 700, B: 690 }, order);
    const walk = await walkOver(list, order);
    for (let turned = 1; turned < pages; turned += 1) await walk.next();
    return { list, walk };
  };
  test.each(['late', 'read'])('by date: a correction goes on; what comes back starts again (%s)', async (reading) => {
    const { list, walk } = await at('newest', 3);
    const after = async () => {
      if (reading === 'read') await walk.readAgain();
      return walk.next();
    };
    correct(list, walk, idsOf(walk.page())[3]!);
    // A movement came up to the page: it is there after the reading, and first on the next one without it.
    const [ids, shown] = [list.ids(), new Set(idsOf(walk.page()))];
    const next = await after();
    expect(next.takenBack).toBeUndefined();
    const met = reading === 'read' ? 150 : 149;
    expect(idsOf(next)).toEqual(ids.slice(met, met + 50));
    expect(ids.slice(100, met).filter((id) => !shown.has(id))).toEqual(reading === 'read' ? [ids[149]] : []);
    list.giveBack(['A-1']);
    walk.change('returned');
    expect(where(await after())).toEqual({ offset: 0, takenBack: 'longList' });
  });
  test.each(['most_repeated', 'newest'] as const)(
    '%s: "Seguinte" on a list that was not read again reads it first; when that fails she stays, and can try again',
    async (order) => {
      const { list, walk } = await at(order, 2);
      const before = walk.page();
      correct(list, walk, idsOf(before)[0]!);
      list.fail(true);
      await expect(walk.next()).rejects.toThrow('no answer');
      expect(walk.page()).toBe(before);
      list.fail(false);
      expect(idsOf(await walk.next())[0]).toBe(list.ids()[99]);
    },
  );
  test('by date: a rule starts it again only when it can have hidden something', async () => {
    const { list, walk } = await at('newest', 3);
    ruleTakes(list, walk, list.ids().slice(0, 30));
    await walk.readAgain();
    expect((await walk.next()).takenBack).toBeUndefined();
    ruleTakes(list, walk, list.ids().slice(0, 90));
    await walk.readAgain();
    expect(where(await walk.next())).toEqual({ offset: 0, takenBack: 'longList' });
  });
  test('most repeated first: the rows stay, and it starts again when they are no longer in place', async () => {
    const { list, walk } = await at('most_repeated', 2);
    const page = idsOf(walk.page());
    // A is still the largest set: nothing else moved.
    correct(list, walk, page[0]!);
    expect(idsOf(await walk.readAgain()).slice(0, 49)).toEqual(page.slice(1));
    expect(where(await walk.next())).toEqual({ offset: 100, takenBack: undefined });
    for (const id of idsOf(walk.page()).slice(0, 10)) correct(list, walk, id);
    const left = idsOf(walk.page()).slice(10);
    expect(idsOf(await walk.readAgain())).toEqual(left);
    expect(where(await walk.next())).toEqual({ offset: 0, takenBack: 'longList' });
    ruleTakes(list, walk, list.of('B').slice(0, 5));
    expect(where(await walk.next())).toEqual({ offset: 0, takenBack: 'longList' });
  });
});
