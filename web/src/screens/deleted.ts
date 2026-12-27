// What is told at the start when nothing is left: it goes with the visit, and
// the browser keeps nothing else.
import { formatCounted } from '../format';
import { messages } from '../messages';

export const HOME_PATH = '/';

/** All the data, or the last account, by how many movements went with it. */
type Deleted = 'everything' | number;
type Visit = { deleted?: Deleted; emptied?: true } | null;

/** For the visit to the start after a deletion that left no account. */
export const firstRunAfter = (deleted: Deleted) => ({ deleted }) satisfies Visit;

/** For the visit to the start when it was another window that left nothing. */
export const FIRST_RUN_AGAIN = { emptied: true } satisfies Visit;
/** Nothing that was read before this visit is still true. */
export const startsAgain = (visit: unknown) =>
  (visit as Visit)?.deleted !== undefined || (visit as Visit)?.emptied === true;

const { done, doneNothing } = messages.accounts.deletion;
/** `Conta eliminada. 12 movimentos removidos.` */
export const deletedText = (removed: number) => (removed === 0 ? doneNothing : formatCounted(removed, done));

/** What was deleted right before this visit, in words, and what is left to do about it. */
export function deletedBefore(visit: unknown): { title: string; text?: string } | undefined {
  const deleted = (visit as Visit)?.deleted;
  if (deleted === undefined) {
    return undefined;
  }
  const { done: everything, otherPages } = messages.settings.deletion;
  return deleted === 'everything' ? { title: everything, text: otherPages } : { title: deletedText(deleted) };
}
