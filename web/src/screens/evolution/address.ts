import type { Limits } from '../transactions/address';

/** "Evolução" of these months, this account and this category; without them, the last twelve of all. */
export function evolutionOf({ from, to, accountId, categoryId }: Pick<Limits, 'from' | 'to' | 'accountId' | 'categoryId'>) {
  const query = new URLSearchParams();
  Object.entries({ from, to, account_id: accountId, category_id: categoryId }).forEach(
    ([name, value]) => value !== undefined && query.set(name, value),
  );
  return query.size === 0 ? '/evolucao' : `/evolucao?${query}`;
}

/** Kept with the visit to a list, which can then lead back to what she was comparing. */
export type FromEvolution = { evolution: Pick<Limits, 'from' | 'to' | 'accountId' | 'categoryId'> };
export const cameFromEvolution = (evolution: FromEvolution['evolution']): FromEvolution => ({ evolution });
export const evolutionBefore = (state: unknown): FromEvolution['evolution'] | undefined =>
  (state as Partial<FromEvolution> | null)?.evolution;
