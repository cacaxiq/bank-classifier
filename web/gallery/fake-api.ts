// Stands for the application in the gallery: the answers of the contract,
// from invented data kept in this page. Nothing is sent anywhere.
import type { Account, AccountInput, Category, HeldBack, Import, Rule, RuleChange, RuleInput } from '../src/api/client';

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
  /** The answers of the reports, by the end of their address. */
  reports?: (report: string, query: URLSearchParams) => unknown;
  /** `loading` answers nothing; `failing` refuses what changes something; `failed` refuses all. */
  mode?: 'loading' | 'failing' | 'failed';
};

export function answerWith({ rules = [], categories = [], imports = [], accounts = [], heldBack = [], reports, mode }: FakeData) {
  let theRules = rules;
  let theImports = imports;
  let theAccounts = accounts;
  const page = (items: readonly unknown[], query: URLSearchParams) => {
    const offset = Number(query.get('offset') ?? 0);
    return json({ items: items.slice(offset, offset + Number(query.get('limit') ?? 50)), total_count: items.length });
  };
  const nameOf = (id: string) => categories.find((category) => category.id === id)?.name ?? id;
  const outcome = (rule: Rule, changed_count: number) => ({ rule, changed_count, held_back: heldBack });

  window.fetch = async (address, options = {}) => {
    const { pathname, searchParams } = new URL(String(address), window.location.origin);
    const method = options.method ?? 'GET';
    const body = typeof options.body === 'string' ? (JSON.parse(options.body) as unknown) : undefined;
    if (pathname === '/api/session') return new Response(null, { status: 204 });
    if (mode === 'loading') return never();
    if (mode === 'failed') return problem(500, 'unexpected_error');
    if (pathname === '/api/rules/preview') {
      const { rule_id } = body as { rule_id?: string };
      const applies = rule_id === undefined ? 12 : (theRules.find(({ id }) => id === rule_id)?.decided_count ?? 0);
      return json({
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
      case 'GET categories':
        return json(categories);
      case 'GET rules':
        return page(theRules, searchParams);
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
        return json(outcome(rule, 12), 201);
      }
      case 'PATCH rules': {
        const old = theRules.find((rule) => rule.id === id);
        if (!old) return problem(404, 'not_found');
        const changed = { ...old, ...(body as RuleChange) };
        const rule = { ...changed, category_name: nameOf(changed.category_id) };
        theRules = theRules.map((one) => (one.id === id ? rule : one));
        return json(outcome(rule, 3));
      }
      case 'DELETE rules': {
        const old = theRules.find((rule) => rule.id === id);
        theRules = theRules.filter((rule) => rule !== old);
        return old ? json({ changed_count: old.decided_count }) : problem(404, 'not_found');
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
