// Stands for the application in the gallery: the answers of the contract,
// from invented data kept in this page. Nothing is sent anywhere.
import type {
  Account,
  AccountInput,
  Category,
  CategoryChange,
  CategoryInput,
  HeldBack,
  Import,
  LeftByHand,
  Rule,
  RuleChange,
  RuleInput,
  RuleOutcome,
  RulePreview,
  RulePreviewInput,
  StorageLocation,
} from '../src/api/client';

const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });
const problem = (status: number, code: string) => json({ type: 'about:blank', title: '', status, code }, status);
const never = () => new Promise<Response>(() => {});

export type FakeData = {
  rules?: Rule[];
  categories?: Category[];
  imports?: Import[];
  accounts?: Account[];
  /** What an older rule keeps, in every answer about a rule. */
  heldBack?: HeldBack[];
  /** What stays set by hand after any change or deletion of a rule. */
  left?: LeftByHand;
  /** Where the data is, when it is not the usual place. */
  storage?: Partial<StorageLocation>;
  /** The answers of the reports, by the end of their address. */
  reports?: (report: string, query: URLSearchParams) => unknown;
  /** The list of movements; undefined when what it is limited to is not there. */
  transactions?: (query: URLSearchParams) => unknown;
  /** What a new rule does to the movements: answers with what changed. Without it, always twelve. */
  onRule?: (rule: RuleInput) => Pick<RuleOutcome, 'changed_count' | 'group_left_out_count'>;
  /** The numbers of a rule before it exists. Without it, always twelve. */
  onPreview?: (input: RulePreviewInput) => RulePreview;
  /** `loading` answers nothing; `failing` refuses what changes something; `failed` refuses all. */
  mode?: 'loading' | 'failing' | 'failed';
};

export function answerWith({ rules = [], categories = [], imports = [], accounts = [], heldBack = [], left, storage, reports, transactions, onRule, onPreview, mode }: FakeData) {
  let theRules = rules;
  let theImports = imports;
  let theAccounts = accounts;
  let theCategories = categories;
  const page = (items: readonly unknown[], query: URLSearchParams) => {
    const offset = Number(query.get('offset') ?? 0);
    return json({ items: items.slice(offset, offset + Number(query.get('limit') ?? 50)), total_count: items.length });
  };
  const nameOf = (id: string) => theCategories.find((category) => category.id === id)?.name ?? id;
  const outcome = (rule: Rule, changed_count: number) => ({ rule, changed_count, held_back: heldBack });

  window.fetch = async (address, options = {}) => {
    const { pathname, searchParams } = new URL(String(address), window.location.origin);
    const method = options.method ?? 'GET';
    const body = typeof options.body === 'string' ? (JSON.parse(options.body) as unknown) : undefined;
    if (pathname === '/api/session') return new Response(null, { status: 204 });
    if (mode === 'loading') return never();
    if (mode === 'failed') return problem(500, 'unexpected_error');
    if (pathname === '/api/rules/preview') {
      if (onPreview) return json(onPreview(body as RulePreviewInput));
      const { rule_id } = body as { rule_id?: string };
      const applies = rule_id === undefined ? 12 : (theRules.find(({ id }) => id === rule_id)?.decided_count ?? 0);
      return json({
        ...(rule_id === undefined ? {} : { released_count: Math.floor(applies / 4) }),
        applies_count: applies,
        match_count: applies + heldBack.reduce((sum, { transaction_count }) => sum + transaction_count, 0),
        held_back: heldBack,
        examples:
          applies === 0
            ? []
            : [
                { description: 'COMPRA 4821 GINASIO INVENTADO', count: Math.max(1, applies - 1) },
                ...(applies > 1 ? [{ description: 'DD GINASIO INVENTADO MENSALIDADE', count: 1 }] : []),
              ],
      });
    }
    if (pathname.startsWith('/api/reports/') && reports) {
      return json(reports(pathname.slice('/api/reports/'.length), searchParams));
    }
    if (mode === 'failing' && method !== 'GET') return problem(500, 'unexpected_error');
    const [, , resource, id] = pathname.split('/').map(decodeURIComponent);
    switch (`${method} ${resource}`) {
      case 'GET accounts':
        return json(theAccounts);
      case 'POST accounts': {
        const input = body as AccountInput;
        if (theAccounts.some(({ name }) => name === input.name)) return problem(409, 'name_taken');
        const created: Account = { ...input, id: `nova-${theAccounts.length}`, has_mapping: false, transaction_count: 0 };
        theAccounts = [...theAccounts, created];
        return json(created, 201);
      }
      case 'DELETE accounts': {
        const old = theAccounts.find((one) => one.id === id);
        theAccounts = theAccounts.filter((one) => one !== old);
        return old ? json({ removed_transactions: old.transaction_count }) : problem(404, 'not_found');
      }
      case 'GET settings':
        return json({ location: '/Users/pessoa-inventada/Library/Application Support/bank-classifier', folder_readable_by_others: false, ...storage });
      case 'POST data':
        [theAccounts, theImports] = [[], []];
        return new Response(null, { status: 204 });
      case 'GET categories':
        return json(theCategories);
      case 'POST categories': {
        const input = body as CategoryInput;
        if (theCategories.some(({ name }) => name.toLowerCase() === input.name.toLowerCase())) {
          return problem(409, 'name_taken');
        }
        const created: Category = {
          ...input,
          id: `nova-${theCategories.length}`,
          is_system: false,
          transaction_count: 0,
          rule_count: 0,
        };
        theCategories = [...theCategories, created];
        return json(created, 201);
      }
      case 'PATCH categories': {
        const old = theCategories.find((one) => one.id === id);
        if (!old) return problem(404, 'not_found');
        const input = body as CategoryChange;
        const changed: Category = {
          ...old,
          ...input,
          fixed_commitment: (input.kind ?? old.kind) === 'spending' && (input.fixed_commitment ?? old.fixed_commitment),
        };
        theCategories = theCategories.map((one) => (one === old ? changed : one));
        return json(changed);
      }
      case 'DELETE categories': {
        const old = theCategories.find((one) => one.id === id);
        if (!old) return problem(404, 'not_found');
        const deleted = theRules.filter(({ category_id }) => category_id === id);
        theRules = theRules.filter((rule) => !deleted.includes(rule));
        theCategories = theCategories
          .filter((one) => one !== old)
          .map((one) =>
            one.id === searchParams.get('move_to')
              ? { ...one, transaction_count: one.transaction_count + old.transaction_count }
              : one,
          );
        const moves = searchParams.get('rules') !== 'delete' && searchParams.get('move_to') !== theCategories.find(({ kind }) => kind === 'uncategorized')?.id;
        return json({
          moved_transactions: old.transaction_count,
          moved_rules: moves ? deleted.length : 0,
          deleted_rules: moves ? [] : deleted,
        });
      }
      case 'GET rules': {
        const of = searchParams.get('category_id');
        return page(of === null ? theRules : theRules.filter(({ category_id }) => category_id === of), searchParams);
      }
      case 'GET transactions': {
        const listed = transactions?.(searchParams);
        return listed === undefined ? problem(404, 'not_found') : json(listed);
      }
      case 'GET imports':
        return page(theImports, searchParams);
      case 'POST rules': {
        const input = body as RuleInput;
        const rule: Rule = {
          ...input,
          id: `nova-${theRules.length}`,
          category_name: nameOf(input.category_id),
          origin: 'own',
          sequence: theRules.length + 1,
          decided_count: 12,
        };
        theRules = [...theRules, rule];
        return json({ ...outcome(rule, 12), ...onRule?.(input) }, 201);
      }
      case 'PATCH rules': {
        const old = theRules.find((rule) => rule.id === id);
        if (!old) return problem(404, 'not_found');
        const changed = { ...old, ...(body as RuleChange) };
        const rule = { ...changed, category_name: nameOf(changed.category_id) };
        theRules = theRules.map((one) => (one.id === id ? rule : one));
        return json({ ...outcome(rule, 3), left_by_hand: left });
      }
      case 'DELETE rules': {
        const old = theRules.find((rule) => rule.id === id);
        theRules = theRules.filter((rule) => rule !== old);
        return old ? json({ changed_count: old.decided_count, left_by_hand: left }) : problem(404, 'not_found');
      }
      case 'DELETE imports': {
        const old = theImports.find((one) => one.id === id);
        theImports = theImports.filter((one) => one !== old);
        return old ? json({ removed_transactions: old.transaction_count }) : problem(404, 'not_found');
      }
      default:
        return problem(404, 'not_found');
    }
  };
}
