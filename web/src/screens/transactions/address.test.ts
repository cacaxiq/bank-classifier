import { expect, test } from 'vitest';
import { importInto, limitsOf, movementsOf, reportOf, type Limits } from './address';

const GROUP = '0f8fad5b-d9cb-469f-a165-70867728950e';
const read = (address: string) => {
  const limits = limitsOf(new URL(address, 'http://localhost').searchParams);
  return Object.fromEntries(Object.entries(limits).filter(([, value]) => value !== undefined));
};
const month = { from: '2026-03', to: '2026-03' };

test.each<[Limits, string]>([
  [{}, '/movimentos'],
  [{ categoryId: 'a b', accountId: 'c' }, '/movimentos?category_id=a%20b&account_id=c'],
  // SP-012 Behavior 6, line by line.
  [{ ...month, countedAs: 'income' }, '/movimentos?from=2026-03&to=2026-03&counted_as=income'],
  [{ ...month, countedAs: 'counted', accountId: 'c' }, '/movimentos?account_id=c&from=2026-03&to=2026-03&counted_as=counted'],
  [{ ...month, categoryId: 'x' }, '/movimentos?category_id=x&from=2026-03&to=2026-03'],
  [{ ...month, categoryId: 'x', direction: 'out' }, '/movimentos?category_id=x&from=2026-03&to=2026-03&direction=out'],
  [
    { ...month, countedAs: 'spending', fixedCommitment: false },
    '/movimentos?from=2026-03&to=2026-03&counted_as=spending&fixed_commitment=false',
  ],
  [
    { ...month, groupId: GROUP, direction: 'out', countedAs: 'counted' },
    `/movimentos?from=2026-03&to=2026-03&direction=out&counted_as=counted&group_id=${GROUP}`,
  ],
])('SP-012 Behavior 6: %o is an address, and is read back from it', (limits, address) => {
  expect(movementsOf(limits)).toBe(address);
  expect(read(address)).toEqual(limits);
});

test.each([
  ['from=2026-13&to=março'],
  ['from=2026-3'],
  // No month is in it.
  ['from=2026-04&to=2026-03'],
  ['direction=both'],
  ['counted_as=internal_transfer'],
  ['fixed_commitment=1'],
  ['group_id=COMPRA'],
  ['category_id=&account_id='],
  ['outra=coisa'],
])('SP-012 Behavior 7: a value that is not accepted is ignored: %s', (query) => {
  expect(read(`/movimentos?${query}`)).toEqual({});
});

test('the import into an account, and the report of a month', () => {
  expect(importInto(undefined)).toBe('/importar');
  expect(importInto('a b')).toBe('/importar?account_id=a%20b');
  expect(reportOf({})).toBe('/relatorio');
  expect(reportOf({ month: '2026-03', accountId: 'c' })).toBe('/relatorio?month=2026-03&account_id=c');
});
