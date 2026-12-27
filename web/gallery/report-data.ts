// A year of invented movements, and the reports of them, calculated here as the
// application does: every figure is the sum of the same rows.
import type { Category, CategoryTotal, Evolution, EvolutionPoint, Summary } from '../src/api/client';

type Kind = Category['kind'];
export type Row = { month: string; day: number; place: string; cents: number; category: string; kind: Kind; account: string };

export const CARD = 'cartao';
export const CHECKING = 'ordem';

const FIXED = new Set(['Habitação', 'Contas da casa', 'Seguros', 'Subscrições']);
const KINDS: Record<string, Kind> = {
  Salário: 'income',
  Reembolsos: 'income',
  'Outros rendimentos': 'income',
  'Por categorizar': 'uncategorized',
  'Pagamento do cartão de crédito': 'internal_transfer',
};
type Entry = [day: number, place: string, euros: number, category: string, account?: string];
const MONTH: Entry[] = [
  [1, 'TRF ORDENADO EMPRESA INVENTADA', 1512.4, 'Salário'],
  [2, 'RENDA DE CASA INVENTADA', -650, 'Habitação'],
  [3, 'DD ELETRICIDADE INVENTADA', -61.84, 'Contas da casa'],
  [5, 'COMPRA CONTINENTE MATOSINHOS', -83.1, 'Supermercado', CARD],
  [6, 'STREAMING INVENTADO', -10.99, 'Subscrições', CARD],
  [8, 'POSTO DE COMBUSTIVEL INVENTADO', -55, 'Transportes e combustível', CARD],
  [9, 'RESTAURANTE DE LADO NENHUM', -34.8, 'Restauração', CARD],
  [11, 'PAGAMENTO CARTAO DE CREDITO', -300, 'Pagamento do cartão de crédito'],
  [12, 'COMPRA CONTINENTE MATOSINHOS', -45.1, 'Supermercado', CARD],
  [13, 'LEV ATM RUA INVENTADA', -40, 'Levantamentos'],
  [14, 'SEGURO AUTOMOVEL INVENTADO', -27.9, 'Seguros'],
  [16, 'FARMÁCIA SÃO JOÃO', -12.45, 'Saúde', CARD],
  [19, 'CINEMA INVENTADO', -14.3, 'Lazer e cultura', CARD],
  [21, 'CAFE CENTRAL', -1.2, 'Restauração', CARD],
  [24, 'COMPRA CONTINENTE MATOSINHOS', -62.3, 'Supermercado', CARD],
  [28, 'COM.MAN.CONTA PACOTE', -5.2, 'Comissões bancárias'],
];
/** What makes some months different, by how many months back they are. */
const APART: Record<number, Entry[]> = {
  0: [
    [15, 'GINASIO INVENTADO', -29.9, 'Por categorizar', CARD],
    [17, 'TRF MB WAY P/ NOME INVENTADO', -12.5, 'Por categorizar'],
    [18, 'TRF MB WAY DE NOME INVENTADO', 15, 'Por categorizar'],
    [18, 'REEMBOLSO LOJA INVENTADA', 20, 'Reembolsos'],
  ],
  3: [[22, 'SUBSIDIO DE NATAL EMPRESA INVENTADA', 1512.4, 'Salário'], [20, 'LOJA DE PRENDAS INVENTADA', -412.6, 'Lazer e cultura', CARD]],
  7: [[4, 'AGENCIA DE VIAGENS INVENTADA', -1240, 'Lazer e cultura', CARD]],
  8: [[2, 'SUBSIDIO DE FERIAS EMPRESA INVENTADA', 1512.4, 'Salário']],
  10: [[9, 'OFICINA INVENTADA', -684.2, 'Transportes e combustível']],
};

const at = (month: string) => Number(month.slice(0, 4)) * 12 + Number(month.slice(5)) - 1;
const monthAt = (number: number) => `${Math.floor(number / 12)}-${String((number % 12) + 1).padStart(2, '0')}`;
const LATEST = at('2026-03');

/**
 * This many months until March 2026; `without`: those with no movement;
 * `cardFrom`, `cardUntil`: when the card starts and its last month, all counted
 * back; `until`: the last day.
 */
export function rowsOf(
  months: number,
  {
    without = [],
    cardFrom = Infinity,
    cardUntil = 0,
    until = 31,
  }: { without?: number[]; cardFrom?: number; cardUntil?: number; until?: number } = {},
): Row[] {
  return Array.from({ length: months }, (_, back) => back)
    .filter((back) => !without.includes(back))
    .flatMap((back) =>
      [...MONTH, ...(APART[back] ?? [])]
        .filter(([, , , , account = CHECKING]) => account === CHECKING || (back <= cardFrom && back >= cardUntil))
        .filter(([day]) => back > 0 || day <= until)
        .map(([day, place, euros, category, account = CHECKING], index) => {
          const moves = euros < 0 && !FIXED.has(category) ? 1 + ((back * 7 + index * 5) % 9) / 10 : 1;
          return {
            month: monthAt(LATEST - back),
            day,
            place,
            cents: Math.round(euros * 100 * moves),
            category,
            kind: KINDS[category] ?? 'spending',
            account,
          };
        }),
    );
}

const sum = (rows: readonly Row[]) => rows.reduce((total, { cents }) => total + cents, 0);
const sideOf = (rows: readonly Row[], side: 'in' | 'out') =>
  rows.filter(({ kind, cents }) =>
    kind === 'uncategorized' ? cents > 0 === (side === 'in') : kind === (side === 'in' ? 'income' : 'spending'),
  );

/** An id of the form the addresses take, always the same for the same name. */
export const idOf = (name: string) => {
  const hash = [...name].reduce((total, letter) => (total * 31 + letter.charCodeAt(0)) % 0xffffffff, 7);
  return `${hash.toString(16).padStart(8, '0')}-0000-4000-8000-000000000000`;
};

function groupBy(rows: readonly Row[], name: (row: Row) => string, sign: 1 | -1) {
  const names = [...new Set(rows.map(name))];
  return names
    .map((one) => {
      const own = rows.filter((row) => name(row) === one);
      return { name: one, rows: own, total: sign * sum(own) };
    })
    .sort((one, other) => other.total - one.total);
}
function categoryTotals(rows: readonly Row[], sign: 1 | -1): CategoryTotal[] {
  const whole = sign * sum(rows);
  return groupBy(rows, ({ category }) => category, sign).map(({ name, rows: own, total }) => ({
    category_id: idOf(name),
    category_name: name,
    category_kind: own[0]!.kind,
    total_cents: total,
    share_basis_points: whole === 0 ? 0 : Math.round((total * 10_000) / whole),
    transaction_count: own.length,
    fixed_commitment: FIXED.has(name),
  }));
}
const datesOf = (rows: readonly Row[]) => {
  const dates = rows.map(({ month, day }) => `${month}-${String(day).padStart(2, '0')}`).sort();
  return { first_movement_date: dates[0], last_movement_date: dates.at(-1) };
};
const figures = (rows: readonly Row[]) => {
  const [income_cents, spending_cents] = [sum(sideOf(rows, 'in')), -sum(sideOf(rows, 'out'))];
  return { income_cents, spending_cents, balance_cents: income_cents - spending_cents };
};
const apart = (rows: readonly Row[], kind: Kind) => {
  const own = rows.filter((row) => row.kind === kind);
  return {
    transaction_count: own.length,
    in_cents: sum(own.filter(({ cents }) => cents > 0)),
    out_cents: -sum(own.filter(({ cents }) => cents < 0)),
  };
};

/** Bills whose purchases are not there: those from before the card starts. */
function olderPayments(all: readonly Row[], rows: readonly Row[]): Summary['older_card_payments'] {
  const card = all.filter(({ account }) => account === CARD);
  const starts = card.map(({ month }) => month).sort()[0];
  const bills = rows.filter(({ kind, month }) => kind === 'internal_transfer' && starts !== undefined && month < starts);
  return bills.length === 0
    ? undefined
    : {
        transaction_count: bills.length,
        total_cents: -sum(bills),
        card_account_id: CARD,
        card_account_name: 'Cartão',
        card_first_movement_date: datesOf(card).first_movement_date!,
      };
}

function summaryOf(all: readonly Row[], rows: readonly Row[], accounts_behind: Behind): Summary {
  const spending = sideOf(rows, 'out');
  const fixed = -sum(spending.filter(({ category }) => FIXED.has(category)));
  const { income_cents, spending_cents, balance_cents } = figures(rows);
  return {
    ...datesOf(rows),
    accounts_behind,
    income_cents,
    spending_cents,
    balance_cents,
    income_by_category: categoryTotals(sideOf(rows, 'in'), 1),
    spending_by_category: categoryTotals(spending, -1),
    fixed_commitments_cents: fixed,
    other_spending_cents: spending_cents - fixed,
    fixed_commitments_share_of_income_basis_points:
      income_cents === 0 ? undefined : Math.round((fixed * 10_000) / income_cents),
    internal_transfers: apart(rows, 'internal_transfer'),
    uncategorized: apart(rows, 'uncategorized'),
    older_card_payments: olderPayments(all, rows),
    top_spending_groups: groupBy(spending, ({ place }) => place, -1)
      .slice(0, 10)
      .map(({ name, rows: own, total }) => ({
        group_id: idOf(`${name} ${own[0]!.month}`),
        name,
        transaction_count: own.length,
        total_cents: total,
      })),
  };
}

type Behind = Summary['accounts_behind'];
/** Those that leave a month of the period in doubt. */
const behindUntil = (behind: Behind, to: string) => behind.filter(({ in_doubt_from }) => in_doubt_from <= to);

/** Before the first card, or in its month when it begins late. Another card that begins later took its place. */
function beforeCard(all: readonly Row[], month: string): boolean {
  const first = datesOf(all.filter(({ account }) => account !== CHECKING)).first_movement_date;
  return first !== undefined && (month < first.slice(0, 7) || (first.startsWith(month) && Number(first.slice(8)) >= 8));
}

function evolutionOf(all: readonly Row[], rows: readonly Row[], behind: Behind, doubt: (month: string) => boolean, query: URLSearchParams): Evolution {
  const months = [...new Set(rows.map(({ month }) => month))].sort();
  if (months.length === 0) {
    return { accounts_behind: [], months_before_card: [], points: [] };
  }
  const to = query.get('to') ?? months.at(-1)!;
  const from = query.get('from') ?? monthAt(Math.max(at(to) - 11, at(months[0]!)));
  const categoryId = query.get('category_id');
  const points: EvolutionPoint[] = [];
  for (let number = at(from); number <= at(to); number += 1) {
    const own = rows.filter(({ month }) => month === monthAt(number));
    const point: EvolutionPoint = { month: monthAt(number), ...figures(own) };
    if (categoryId !== null) {
      const ofCategory = own.filter(({ category }) => idOf(category) === categoryId);
      const total = Math.abs(sum(ofCategory));
      const before = points.at(-1)?.category_total_cents;
      point.category_total_cents = total;
      if (before !== undefined) {
        point.category_change_cents = total - before;
        if (before !== 0) {
          point.category_change_basis_points = Math.round(((total - before) * 10_000) / Math.abs(before));
        }
      }
    }
    points.push(point);
  }
  const inRange = rows.filter(({ month }) => month >= from && month <= to);
  return {
    ...datesOf(inRange),
    accounts_behind: behindUntil(behind, to),
    months_before_card: query.get('account_id') === null ? points.map(({ month }) => month).filter(doubt) : [],
    older_card_payments: olderPayments(all, inRange),
    points,
  };
}

/** What the reports answer over these rows. Which accounts are behind is given: the rule is of the application. */
export const reportsOver = (all: readonly Row[], accountsBehind: Behind = [], doubt: (month: string) => boolean = (month) => beforeCard(all, month)) => (report: string, query: URLSearchParams) => {
  const behind = query.get('account_id') === null ? accountsBehind : [];
  const rows = all.filter(({ account }) => query.get('account_id') === null || account === query.get('account_id'));
  switch (report) {
    case 'months':
      return { months: [...new Set(rows.map(({ month }) => month))].sort().reverse() };
    case 'evolution':
      return evolutionOf(all, rows, behind, doubt, query);
    default:
      return summaryOf(
        all,
        rows.filter(({ month }) => month >= (query.get('from') ?? '') && month <= (query.get('to') ?? '9')),
        behindUntil(behind, query.get('to') ?? '9'),
      );
  }
};

export const REPORT_CATEGORIES: Category[] = [
  ...new Set([...[...MONTH, ...Object.values(APART).flat()].map(([, , , category]) => category), 'Outros rendimentos']),
]
  .sort((one, other) => one.localeCompare(other, 'pt'))
  .map((name) => ({
    id: idOf(name),
    name,
    kind: KINDS[name] ?? 'spending',
    fixed_commitment: FIXED.has(name),
    is_system: name === 'Por categorizar',
    transaction_count: 0,
    rule_count: 0,
  }));

/** The first and the last day with a movement of this account. */
export const daysOf = (rows: readonly Row[], account: string) => datesOf(rows.filter((row) => row.account === account));

/** The card, or the checking account, when it stops before the other. */
export const stoppedAt = (
  account_type: 'credit_card' | 'checking',
  last_movement_date: string,
  in_doubt_from: string,
): Behind[number] => ({
  account_id: account_type === 'credit_card' ? CARD : CHECKING,
  account_name: account_type === 'credit_card' ? 'Cartão' : 'Conta à ordem',
  account_type,
  last_movement_date,
  in_doubt_from,
});
