/** Where the movements are. */
export const MOVEMENTS_PATH = '/movimentos';

/** The names, in the address, of what the list is limited to. */
export const CATEGORY_PARAMETER = 'category_id';
export const ACCOUNT_PARAMETER = 'account_id';

/** The import, with this account already chosen. */
export const importInto = (accountId: string | undefined) =>
  accountId === undefined ? '/importar' : `/importar?${ACCOUNT_PARAMETER}=${encodeURIComponent(accountId)}`;

export type Limits = { categoryId?: string; accountId?: string };

/** The movements of one category, of one account, of both, or all. */
export function movementsOf({ categoryId, accountId }: Limits): string {
  const limits = [
    [CATEGORY_PARAMETER, categoryId],
    [ACCOUNT_PARAMETER, accountId],
  ].flatMap(([name, id]) => (id === undefined ? [] : [`${name}=${encodeURIComponent(id)}`]));
  return limits.length === 0 ? MOVEMENTS_PATH : `${MOVEMENTS_PATH}?${limits.join('&')}`;
}
