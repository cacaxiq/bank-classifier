/** Where the movements are, and the report they can be reached from. */
export const MOVEMENTS_PATH = '/movimentos';
export const REPORT_PATH = '/relatorio';

/** The names, in the address, of what the list is limited to. The API has the same. */
export const CATEGORY_PARAMETER = 'category_id';
export const ACCOUNT_PARAMETER = 'account_id';

/** Totals the movements can be counted in. */
const COUNTED_AS = ['income', 'spending', 'counted'] as const;
const DIRECTIONS = ['in', 'out'] as const;

/** What a list of movements is limited to. Nothing: all of them. */
export type Limits = {
  categoryId?: string;
  accountId?: string;
  /** The first and the last month, `2026-03`, both included. */
  from?: string;
  to?: string;
  direction?: (typeof DIRECTIONS)[number];
  countedAs?: (typeof COUNTED_AS)[number];
  fixedCommitment?: boolean;
  /** The identifier the report gives to a group: one of its movements. */
  groupId?: string;
};

const PARAMETERS = {
  categoryId: CATEGORY_PARAMETER,
  accountId: ACCOUNT_PARAMETER,
  from: 'from',
  to: 'to',
  direction: 'direction',
  countedAs: 'counted_as',
  fixedCommitment: 'fixed_commitment',
  groupId: 'group_id',
} as const satisfies Record<keyof Limits, string>;
const NAMES = Object.keys(PARAMETERS) as (keyof Limits)[];

const addressOf = (path: string, values: readonly (readonly [name: string, value: string | boolean | undefined])[]) => {
  const query = values.flatMap(([name, value]) =>
    value === undefined ? [] : [`${name}=${encodeURIComponent(value)}`],
  );
  return query.length === 0 ? path : `${path}?${query.join('&')}`;
};

/** The import, with this account already chosen. */
export const importInto = (accountId: string | undefined) => addressOf('/importar', [[ACCOUNT_PARAMETER, accountId]]);

/** The report of a month, of all the accounts or of one. */
export const reportOf = ({ month, accountId }: { month?: string; accountId?: string }) =>
  addressOf(REPORT_PATH, [
    ['month', month],
    [ACCOUNT_PARAMETER, accountId],
  ]);

/** The movements within these limits. */
export const movementsOf = (limits: Limits) =>
  addressOf(
    MOVEMENTS_PATH,
    NAMES.map((name) => [PARAMETERS[name], limits[name]]),
  );

const isMonth = (text: string) => /^\d{4}-(0[1-9]|1[0-2])$/.test(text);
const isId = (text: string) => /^[\da-f]{8}(-[\da-f]{4}){3}-[\da-f]{12}$/i.test(text);
const oneOf =
  <Value extends string>(values: readonly Value[]) =>
  (text: string): text is Value =>
    values.some((value) => value === text);

/** What an address limits the list to. A value that is not accepted is as if it was not there. */
export function limitsOf(address: URLSearchParams): Limits {
  const read = <Value extends string>(name: keyof Limits, accepted: (text: string) => text is Value) => {
    const text = address.get(PARAMETERS[name]);
    return text !== null && accepted(text) ? text : undefined;
  };
  const any = (text: string): text is string => text !== '';
  const month = isMonth as (text: string) => text is string;
  const from = read('from', month);
  const to = read('to', month);
  const fixed = read('fixedCommitment', oneOf(['true', 'false']));
  // No month is after `to` and before `from`: neither is taken.
  const backwards = from !== undefined && to !== undefined && from > to;
  return {
    categoryId: read('categoryId', any),
    accountId: read('accountId', any),
    from: backwards ? undefined : from,
    to: backwards ? undefined : to,
    direction: read('direction', oneOf(DIRECTIONS)),
    countedAs: read('countedAs', oneOf(COUNTED_AS)),
    fixedCommitment: fixed === undefined ? undefined : fixed === 'true',
    groupId: read('groupId', isId as (text: string) => text is string),
  };
}

const areEqual = (names: readonly (keyof Limits)[], one: Limits, other: Limits) =>
  names.every((name) => one[name] === other[name]);
/** The same list of movements. */
export const isSameList = (one: Limits, other: Limits) => areEqual(NAMES, one, other);
/** The same list, whatever the account. */
export const isSameButAccount = (one: Limits, other: Limits) =>
  areEqual(NAMES.filter((name) => name !== 'accountId'), one, other);

/** Limited to what is behind a figure, and not only to a category or an account. */
export const isBehindFigure = ({ from, to, direction, countedAs, fixedCommitment, groupId }: Limits) =>
  [from, to, direction, countedAs, fixedCommitment, groupId].some((limit) => limit !== undefined);
/** Another category can take a movement out of the list, or bring one. */
export const dependsOnCategory = ({ categoryId, countedAs, fixedCommitment }: Limits) =>
  [categoryId, countedAs, fixedCommitment].some((limit) => limit !== undefined);
