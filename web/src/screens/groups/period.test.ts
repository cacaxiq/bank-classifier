import { expect, test } from 'vitest';
import { askedBy, groupAt, groupBefore, cameFromGroup, groupsAt, movementsOfGroup } from './address';
import { endsOf, monthsFor, periodOf } from './period';

const ID = '00000000-0000-4000-8000-000000000001';
const MONTHS = ['2026-03', '2026-01', '2025-11'];

test('the three ways of saying of which months', () => {
  expect(periodOf({}, false)).toBe('all');
  expect(periodOf({}, true)).toBe('all');
  expect(periodOf({ from: '2026-01', to: '2026-01' }, false)).toBe('month');
  expect(periodOf({ from: '2026-01', to: '2026-01' }, true)).toBe('range');
  expect(periodOf({ from: '2026-01', to: '2026-03' }, false)).toBe('range');
  expect(periodOf({ from: '2026-01' }, false)).toBe('range');
});

test('an end that is missing goes to the end of the data', () => {
  expect(endsOf({}, MONTHS)).toEqual({ from: '2025-11', to: '2026-03' });
  expect(endsOf({ from: '2026-01' }, MONTHS)).toEqual({ from: '2026-01', to: '2026-03' });
  expect(endsOf({ from: '2027-01' }, MONTHS)).toEqual({ from: '2027-01', to: '2027-01' });
  expect(endsOf({ to: '2020-01' }, MONTHS)).toEqual({ from: '2020-01', to: '2020-01' });
  expect(endsOf({}, [])).toBeUndefined();
});

test('a range starts at what is already shown; a month is the last one of it with movements', () => {
  expect(monthsFor('range', {}, MONTHS)).toEqual({ from: '2025-11', to: '2026-03' });
  expect(monthsFor('range', { from: '2026-01', to: '2026-01' }, MONTHS)).toEqual({ from: '2026-01', to: '2026-01' });
  expect(monthsFor('month', {}, MONTHS)).toEqual({ from: '2026-03', to: '2026-03' });
  expect(monthsFor('month', { from: '2025-11', to: '2026-02' }, MONTHS)).toEqual({ from: '2026-01', to: '2026-01' });
  // Nothing in it: the most recent of all.
  expect(monthsFor('month', { from: '2025-12', to: '2025-12' }, MONTHS)).toEqual({ from: '2026-03', to: '2026-03' });
  expect(monthsFor('all', { from: '2026-01', to: '2026-01' }, MONTHS)).toEqual({ from: undefined, to: undefined });
  expect(monthsFor('month', {}, [])).toEqual({ from: undefined, to: undefined });
});

test('an address has months, identifiers, fixed words and a number, and is read back', () => {
  const at = { from: '2026-01', to: '2026-03', accountId: ID, direction: 'in' as const, page: 3 };
  expect(groupsAt(at)).toBe(`/grupos?direction=in&from=2026-01&to=2026-03&account_id=${ID}&page=3`);
  expect(askedBy(new URL(groupAt(at, ID), 'http://x').searchParams)).toEqual({ ...at, groupId: ID });
  const first = { direction: 'out' as const, page: 1 };
  expect(groupsAt(first)).toBe('/grupos');
  expect(askedBy(new URLSearchParams())).toEqual({ ...first, from: undefined, to: undefined, accountId: undefined, groupId: undefined });
  for (const page of ['0', '-1', '1.5', 'x', '1e3', '']) {
    expect(askedBy(new URLSearchParams({ page })).page).toBe(1);
  }
  expect(askedBy(new URLSearchParams('group_id=PINGO DOCE&direction=both'))).toMatchObject({ groupId: undefined, direction: 'out' });
  expect(movementsOfGroup(first, ID)).toBe(`/movimentos?direction=out&counted_as=counted&group_id=${ID}`);
  expect(groupBefore(cameFromGroup(first, ID))).toEqual({ at: first, id: ID });
  expect(groupBefore(null)).toBeUndefined();
});
