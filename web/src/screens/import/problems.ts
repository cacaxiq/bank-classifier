import { ApiFailure } from '../../api/client';
import { messages } from '../../messages';

const { problems } = messages.import;

/** The names Excel gives to its files. */
const isOfExcel = (name: string) => /\.xls[xmb]?$/i.test(name);

/** What is wrong with the file itself; undefined when it is something else. Each way out is in a line of its own. */
export function fileProblem(failure: unknown, fileName = ''): string | undefined {
  const problem = whatIsWrong(failure);
  const code = failure instanceof ApiFailure ? failure.code : undefined;
  if (problem === undefined || code === 'file_too_large' || !isOfExcel(fileName)) {
    return problem;
  }
  // With no table in the sheet that is read, nobody knows which of these it is; one without a header was opened.
  return [problem, ...(code === 'header_missing' ? [] : [problems.password]), problems.firstSheet].join('\n');
}

function whatIsWrong(failure: unknown): string | undefined {
  switch (failure instanceof ApiFailure ? failure.code : undefined) {
    case 'file_too_large':
      return problems.file_too_large;
    case 'file_type_not_accepted':
      return `${problems.file_not_readable} ${problems.openedByExcel}`;
    case 'file_not_readable':
      return problems.file_not_readable;
    case 'header_missing':
      return problems.header_missing;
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
    case 'debit_credit_columns':
      return problems.debit_credit_columns;
    default:
      return fileProblem(failure) ?? messages.errors.unexpected;
  }
}

/** One of the columns of debit and credit was chosen as the only amount. */
export const needsTwoColumns = (failure: unknown) =>
  failure instanceof ApiFailure && failure.code === 'debit_credit_columns';

/** Why the file was not read with another line as the header: the choice of columns has nothing to do with it. */
export const headerProblem = (failure: unknown) =>
  failure instanceof ApiFailure && failure.code === 'mapping_invalid'
    ? messages.errors.unexpected
    : importProblem(failure);
