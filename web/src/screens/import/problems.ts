import { ApiFailure } from '../../api/client';
import { messages } from '../../messages';

const { problems } = messages.import;

/** What is wrong with the file itself; undefined when it is something else. */
export function fileProblem(failure: unknown): string | undefined {
  switch (failure instanceof ApiFailure ? failure.code : undefined) {
    case 'file_too_large':
      return problems.file_too_large;
    case 'file_type_not_accepted':
    case 'file_not_readable':
      return problems.file_not_readable;
    default:
      return undefined;
  }
}

/** The message of any failure of the import. */
export function importProblem(failure: unknown): string {
  switch (failure instanceof ApiFailure ? failure.code : undefined) {
    case 'no_readable_rows':
      return problems.no_readable_rows;
    case 'sign_required':
      return messages.import.columns.sign.missing;
    case 'layout_changed':
      return messages.import.columns.layoutChanged;
    case 'not_found':
      return problems.account_gone;
    case 'mapping_invalid':
      return problems.mapping_invalid;
    default:
      return fileProblem(failure) ?? messages.errors.unexpected;
  }
}
