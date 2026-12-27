import { ApiFailure, type Category } from '../../api/client';
import { messages } from '../../messages';

const copy = messages.categories.form;

/** The limit of the contract, counted in characters as the back end does. */
const NAME_MAX_LENGTH = 60;

/** Why it cannot be the name of a category; undefined when it can, as far as is known here. */
export function nameProblem(name: string): string | undefined {
  const text = name.trim();
  if (text === '') {
    return copy.nameMissing;
  }
  return [...text].length > NAME_MAX_LENGTH ? copy.nameTooLong : undefined;
}

/** What a refusal says about the name; undefined when it is not about it. */
export function refusedName(failure: unknown): string | undefined {
  switch (failure instanceof ApiFailure ? failure.code : undefined) {
    case 'name_taken':
      return copy.nameTaken;
    // The length was checked here: what is left is a name with nothing to
    // read in it, for example only accents.
    case 'validation_failed':
      return copy.nameMissing;
    default:
      return undefined;
  }
}

export const isGone = (failure: unknown) => failure instanceof ApiFailure && failure.code === 'not_found';

/** The kinds a person can give, in the order of the screen. */
export const KINDS = ['spending', 'income', 'internal_transfer'] as const;
export type Kind = (typeof KINDS)[number];

/** As the application orders them: by name, without case or accents. */
export const byName = (one: Category, other: Category) =>
  one.name.localeCompare(other.name, 'pt', { sensitivity: 'base' });
