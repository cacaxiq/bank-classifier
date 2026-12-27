import type { components, paths } from './schema.gen';
import { storedToken } from './startup-token';

type PathWith<Method extends string> = {
  [Path in keyof paths]: paths[Path] extends Record<Method, object> ? Path : never;
}[keyof paths];

type Schemas = components['schemas'];
export type Account = Schemas['Account'];
export type AccountInput = Schemas['AccountInput'];
export type ProblemCode = Schemas['ProblemCode'];
export type ColumnMapping = Schemas['ColumnMapping'];
export type ImportPreview = Schemas['ImportPreview'];
export type FoundInOtherAccount = Schemas['FoundInOtherAccount'];
export type MappingNotRemembered = Schemas['MappingNotRemembered'];
export type InterpretedRow = Schemas['InterpretedRow'];
export type ImportResult = Schemas['ImportResult'];
export type RejectedRow = Schemas['RejectedRow'];
export type Import = Schemas['Import'];
export type ImportPage = Schemas['ImportPage'];
export type Transaction = Schemas['Transaction'];
export type TransactionPage = Schemas['TransactionPage'];
export type Summary = Schemas['Summary'];
export type MonthsWithData = Schemas['MonthsWithData'];
export type Group = Schemas['Group'];
export type Evolution = Schemas['Evolution'];
export type EvolutionPoint = Schemas['EvolutionPoint'];
export type Category = Schemas['Category'];
export type CategoryTotal = Schemas['CategoryTotal'];
export type Correction = Schemas['Correction'];
export type Rule = Schemas['Rule'];
export type RulePage = Schemas['RulePage'];
export type RuleProposal = Schemas['RuleProposal'];
export type RulePreview = Schemas['RulePreview'];
export type RulePreviewInput = Schemas['RulePreviewInput'];
export type RuleInput = Schemas['RuleInput'];
export type RuleChange = Schemas['RuleChange'];
export type RuleOutcome = Schemas['RuleOutcome'];
export type RuleDirection = Schemas['RuleDirection'];
export type HeldBack = Schemas['HeldBack'];
/** A statement file and the account it belongs to. */
export type Statement = { accountId: string; file: File };

/** What she confirmed: a file that is mostly money in; one whose rows are in another account. */
export type Confirmed = { moneyIn?: boolean; otherAccount?: boolean };

/** The application refused or failed a request, or did not answer it. */
export class ApiFailure extends Error {
  constructor(readonly code: ProblemCode) {
    super(code);
    this.name = 'ApiFailure';
  }
}

/**
 * The only place that calls the API. Adds the start-up token to every
 * request. Rejects when the application does not answer.
 */
async function send(path: string, options: RequestInit = {}): Promise<Response> {
  const token = storedToken();
  return fetch(`/api${path}`, {
    ...options,
    headers: { ...options.headers, ...(token === null ? {} : { Authorization: `Bearer ${token}` }) },
  });
}

/** The values of an address are only identifiers, months, fixed words, numbers and `true` or `false`. */
const get = (path: PathWith<'get'>, query: Readonly<Record<string, boolean | number | string | undefined>> = {}) => {
  const values = Object.entries(query).flatMap(([name, value]) =>
    value === undefined ? [] : [`${name}=${encodeURIComponent(value)}`],
  );
  return send(values.length > 0 ? `${path}?${values.join('&')}` : path);
};
const sendJson = (method: 'POST' | 'PUT' | 'PATCH', path: string, body: unknown) =>
  send(path, {
    method,
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
const post = (path: PathWith<'post'>, body: unknown) => sendJson('POST', path, body);
/** `{name}` in the path is the identifier given. */
const withId = (path: string, id: string) => path.replace(/\{\w+\}/, encodeURIComponent(id));
const put = (path: PathWith<'put'>, id: string, body: unknown) => sendJson('PUT', withId(path, id), body);
const patch = (path: PathWith<'patch'>, id: string, body: unknown) => sendJson('PATCH', withId(path, id), body);
const remove = (path: PathWith<'delete'>, id: string) => send(withId(path, id), { method: 'DELETE' });
/** The browser writes the content type, with the boundary of the parts. */
const upload = (
  path: PathWith<'post'>,
  { accountId, file }: Statement,
  mapping?: ColumnMapping,
  confirmed: Confirmed = {},
) => {
  const body = new FormData();
  body.append('account_id', accountId);
  if (mapping) {
    body.append('mapping', JSON.stringify(mapping));
  }
  if (confirmed.moneyIn) {
    body.append('money_in_confirmed', 'true');
  }
  if (confirmed.otherAccount) {
    body.append('other_account_confirmed', 'true');
  }
  body.append('file', file);
  return send(path, { method: 'POST', body });
};

type SessionLoss = Exclude<SessionState, 'valid'>;

const lossListeners = new Set<(loss: SessionLoss) => void>();
let question: Promise<void> | undefined;

/**
 * Tells when a request found out that this page can never work again: each
 * start of the application has a new address and a new token. Returns the
 * function that stops listening.
 */
export function onSessionLost(listener: (loss: SessionLoss) => void): () => void {
  lossListeners.add(listener);
  return () => lossListeners.delete(listener);
}

/**
 * Leaving the page or reading it again gives up the requests on their way.
 * They fail in Safari and Firefox, and the application did not stop: without
 * this the page said that it had, also to who came back to it.
 */
let isLeaving = false;
/** Something kept her here after all. */
const LEFT_BY_NOW_MS = 5000;
window.addEventListener('beforeunload', () => {
  isLeaving = true;
  setTimeout(() => (isLeaving = false), LEFT_BY_NOW_MS);
});
window.addEventListener('pageshow', () => (isLeaving = false));

/** Requests that fail together share one question. */
async function askAfterFailure(): Promise<void> {
  if (isLeaving) {
    return;
  }
  question ??= checkSession().then((state) => {
    question = undefined;
    if (state !== 'valid' && !isLeaving) {
      lossListeners.forEach((tell) => tell(state));
    }
  });
  return question;
}

/** The body of a success; anything else becomes an `ApiFailure`. */
async function result<Body>(answer: Promise<Response>): Promise<Body> {
  let response: Response;
  let body: unknown;
  try {
    response = await answer;
    body = await response.json();
  } catch {
    // No answer, or one that is not of the API.
    await askAfterFailure();
    throw new ApiFailure('unexpected_error');
  }
  if (!response.ok) {
    const code = (body as Partial<Schemas['Problem']> | null)?.code ?? 'unexpected_error';
    if (code === 'session_required') {
      await askAfterFailure();
      throw new ApiFailure('unexpected_error');
    }
    throw new ApiFailure(code);
  }
  return body as Body;
}

/** The person's accounts, by name. */
export const listAccounts = () => result<Account[]>(get('/accounts'));

export const createAccount = (input: AccountInput) => result<Account>(post('/accounts', input));

/** How the file is read, with this mapping or the one proposed. Stores nothing. */
export const previewStatement = (statement: Statement, mapping?: ColumnMapping) =>
  result<ImportPreview>(upload('/imports/preview', statement, mapping));

const storedListeners = new Set<() => void>();

/**
 * Tells when an import ended and its movements are stored, whatever screen is
 * shown by then: leaving the import does not stop it. Returns the function
 * that stops listening.
 */
export function onImportStored(listener: () => void): () => void {
  storedListeners.add(listener);
  return () => storedListeners.delete(listener);
}

const failedListeners = new Set<(fileName: string) => void>();

/**
 * Tells when an import failed after she left it, so that the screen shown by
 * then can say so. Returns the function that stops listening.
 */
export function onImportFailed(listener: (fileName: string) => void): () => void {
  failedListeners.add(listener);
  return () => failedListeners.delete(listener);
}
/** Called by the step that sent the import, when it is no longer there to say it. */
export const tellImportFailed = (fileName: string) => failedListeners.forEach((tell) => tell(fileName));

export async function importStatement(
  statement: Statement,
  mapping: ColumnMapping,
  confirmed: Confirmed,
): Promise<ImportResult> {
  const stored = await result<ImportResult>(upload('/imports', statement, mapping, confirmed));
  storedListeners.forEach((tell) => tell());
  return stored;
}

/** One page of the files imported, the newest first. */
export const listImports = (page: { limit: number; offset: number }) => result<ImportPage>(get('/imports', page));

/** Removes the import and its movements. Answers with how many went. */
export const deleteImport = (importId: string) =>
  result<Schemas['RemovedCount']>(remove('/imports/{importId}', importId));

/** The categories, with the kind of each one. */
export const listCategories = () => result<Category[]>(get('/categories'));

/** `most_repeated`: first the movements whose place appears most often. */
export type TransactionOrder = Schemas['TransactionOrder'];

/** What a figure is of: both months are included. */
type Period = { from?: string; to?: string; account_id?: string };

/** One page of the movements, newest first unless `order` says otherwise: all, or those within every limit given. */
export const listTransactions = (
  page: Period & {
    limit: number;
    offset: number;
    category_id?: string;
    direction?: Transaction['direction'];
    counted_as?: Schemas['CountedAs'];
    fixed_commitment?: boolean;
    /** Any movement of the group: `not_found` when it is no longer there. */
    group_id?: string;
    order?: TransactionOrder;
  },
) => result<TransactionPage>(get('/transactions', page));

/** The category chosen by hand. Answers with the rule to offer. */
export const correctCategory = (transactionId: string, categoryId: string) =>
  result<Correction>(put('/transactions/{transactionId}/category', transactionId, { category_id: categoryId }));

/** What a new rule would change, and what older rules would keep. Stores nothing. */
export const previewRule = (input: RulePreviewInput) => result<RulePreview>(post('/rules/preview', input));

/** The most the application gives at once. */
const RULES_AT_ONCE = 200;

/** Every rule, from the oldest to the newest: the order in which they win. */
export async function listRules(): Promise<Rule[]> {
  const rules = new Map<string, Rule>();
  for (let offset = 0; ; offset += RULES_AT_ONCE) {
    const { items, total_count } = await result<RulePage>(get('/rules', { limit: RULES_AT_ONCE, offset }));
    items.forEach((rule) => rules.set(rule.id, rule));
    if (items.length === 0 || offset + items.length >= total_count) {
      return [...rules.values()];
    }
  }
}

/** Changes the rule, which keeps its age, and applies every rule again to what it touched. */
export const changeRule = (ruleId: string, change: RuleChange) =>
  result<RuleOutcome>(patch('/rules/{ruleId}', ruleId, change));

/** Removes the rule; the other rules decide what it had decided. */
export const deleteRule = (ruleId: string) => result<Schemas['RuleDeletion']>(remove('/rules/{ruleId}', ruleId));

/** Creates the rule and applies it to what was not set by hand. */
export const createRule = (input: RuleInput) => result<RuleOutcome>(post('/rules', input));

/** The totals of everything imported, or of a period, of an account, or of both. */
export const getSummary = (of: Period = {}) => result<Summary>(get('/reports/summary', of));

/** The months that have movements, `2026-03`, the newest first. */
export const listMonths = (of: Pick<Period, 'account_id'> = {}) => result<MonthsWithData>(get('/reports/months', of));

/** The figures of each month, the oldest first; without a range, of the last twelve with data. */
export const getEvolution = (of: Period & { category_id?: string } = {}) =>
  result<Evolution>(get('/reports/evolution', of));

export type SessionState = 'valid' | 'refused' | 'unreachable';

/** Asks whether the token of this tab is the one of the running application. */
export async function checkSession(): Promise<SessionState> {
  try {
    const { status } = await get('/session');
    if (status === 204) {
      return 'valid';
    }
    return status === 401 ? 'refused' : 'unreachable';
  } catch {
    return 'unreachable';
  }
}
