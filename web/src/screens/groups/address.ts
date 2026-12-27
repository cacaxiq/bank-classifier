import { limitsOf, movementsOf, type Limits } from '../transactions/address';

export const GROUPS_PATH = '/grupos';
/** Under the other, so that the navigation still says where she is. */
export const GROUP_PATH = '/grupos/grupo';

/** What the groups are of. Without months, everything. */
export type GroupsOf = Pick<Limits, 'from' | 'to' | 'accountId'> & { direction: 'in' | 'out' };
/** A page of the list; the first is 1. */
export type GroupsPage = GroupsOf & { page: number };

const address = (path: string, { from, to, accountId, direction, page }: GroupsPage, groupId?: string) => {
  const query = new URLSearchParams();
  Object.entries({
    group_id: groupId,
    direction: direction === 'out' ? undefined : direction,
    from,
    to,
    account_id: accountId,
    page: page === 1 ? undefined : String(page),
  }).forEach(([name, value]) => value !== undefined && query.set(name, value));
  return query.size === 0 ? path : `${path}?${query}`;
};
/** The list. What is not said is as at first: money out, of everything, from the largest. */
export const groupsAt = (at: GroupsPage) => address(GROUPS_PATH, at);
/** One group, and the page of the list it is in. */
export const groupAt = (at: GroupsPage, groupId: string) => address(GROUP_PATH, at, groupId);

/** What an address asks for. A value that is not accepted is as if it was not there. */
export function askedBy(query: URLSearchParams): GroupsPage & { groupId?: string } {
  const { from, to, accountId, direction = 'out', groupId } = limitsOf(query);
  const page = query.get('page') ?? '';
  return { from, to, accountId, direction, groupId, page: /^[1-9]\d{0,5}$/.test(page) ? Number(page) : 1 };
}

/** The same movements in "Movimentos", where each one can be corrected. */
export const movementsOfGroup = ({ from, to, accountId, direction }: GroupsOf, groupId: string) =>
  movementsOf({ from, to, accountId, direction, countedAs: 'counted', groupId });

/** Kept with a visit: the group she came from, only by its identifier and what the list was of. */
export type FromGroup = { group: { at: GroupsPage; id: string } };
export const cameFromGroup = (at: GroupsPage, id: string): FromGroup => ({ group: { at, id } });
export const groupBefore = (state: unknown): FromGroup['group'] | undefined =>
  (state as Partial<FromGroup> | null)?.group;
