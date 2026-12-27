// A year of a checking account and nine months of a card, invented, and what
// their figures are, added up here from the rows: nothing is read from the product.
import type { Row } from './movements';

export const CHECKING = 'Conta à ordem CGD';
export const CARD = 'Cartão CGD';
export const SHOPPING = 'Supermercado';
export const EATING = 'Restauração';
export const CULTURE = 'Lazer e cultura';
export const TRAVEL = 'Viagens';
const HOME = 'Contas da casa';
export const HOUSING = 'Habitação';
const SALARY = 'Salário';
export const RECEIVED = 'Outras receitas';
const BILL = 'Pagamento do cartão de crédito';
export const UNCATEGORIZED = 'Por categorizar';

type Kind = 'spending' | 'income' | 'apart' | 'none';
/** As the starting data has them; what has none is the rest. */
const KINDS: Record<string, Kind> = {
  [SHOPPING]: 'spending',
  [EATING]: 'spending',
  [CULTURE]: 'spending',
  [TRAVEL]: 'spending',
  [HOME]: 'spending',
  [HOUSING]: 'spending',
  [SALARY]: 'income',
  [RECEIVED]: 'income',
  [BILL]: 'apart',
  [UNCATEGORIZED]: 'none',
};
const FIXED = [HOME, HOUSING];
/** What she changes in "Categorias", for the figures expected from there on. */
export const makeSpending = (category: string, { fixed }: { fixed: boolean }) => {
  KINDS[category] = 'spending';
  if (fixed && !FIXED.includes(category)) FIXED.push(category);
};

export type Movement = { account: string; date: string; description: string; cents: number; category: string };
const pad = (number: number) => String(number).padStart(2, '0');
/** April 2025 to March 2026, `2025-04`. */
export const MONTHS = Array.from({ length: 12 }, (_, index) => {
  const at = 3 + index;
  return `${2025 + Math.floor(at / 12)}-${pad((at % 12) + 1)}`;
});
export const LAST = MONTHS.at(-1)!;
export const DECEMBER = '2025-12';
/** The first month of the card. */
const CARD_FROM = 3;
export const RENT = 'RENDA DE CASA INVENTADA';
export const GIFT = 'TRF DE ALGUEM INVENTADO';

const checking = (account: string) =>
  MONTHS.flatMap((month, index): Movement[] => {
    const one = (day: number, description: string, cents: number, category: string): Movement => ({
      account,
      date: `${month}-${pad(day)}`,
      description,
      cents,
      category,
    });
    return [
      one(1, 'TRF ORDENADO EMPRESA X', 150_000 + index * 1000, SALARY),
      one(2, RENT, -60_000, UNCATEGORIZED),
      one(5, 'VIS PAGAMENTO CARTAO DE CREDITO', -(20_000 + index * 111), BILL),
      one(8, 'DD EDP COMERCIAL', -(5_013 + index * 207), HOME),
      // The number changes, the place is the same.
      one(10, `COMPRA ${4000 + index} CONTINENTE MATOSINHOS`, -(9_000 + ((index * 1_733) % 7_000)), SHOPPING),
      one(14, `COMPRA ${7000 + index} CONTINENTE MATOSINHOS`, -(3_100 + ((index * 911) % 2_000)), SHOPPING),
      // Money both ways without a category, and a refund in a place where she spends:
      // a link that forgets the direction does not add up.
      ...(month === DECEMBER
        ? [
            one(13, GIFT, 4_000, UNCATEGORIZED),
            one(12, 'DEPOSITO INVENTADO', 1_575, UNCATEGORIZED),
            one(11, 'COMPRA 4999 CONTINENTE MATOSINHOS', 510, SHOPPING),
          ]
        : []),
    ];
  });
const card = (account: string) =>
  MONTHS.slice(CARD_FROM).flatMap((month, back): Movement[] => {
    const index = back + CARD_FROM;
    const one = (day: number, description: string, cents: number, category: string): Movement => ({
      account,
      date: `${month}-${pad(day)}`,
      description,
      cents,
      category,
    });
    return [
      // The other side of the bill, two days before. The first bill is older than the card.
      ...(back > 0 ? [one(3, 'PAGAMENTO CARTAO DE CREDITO', 20_000 + index * 111, BILL)] : []),
      one(8, 'RESTAURANTE DE LADO NENHUM', -(3_480 + index * 53), EATING),
      one(9, 'CINEMA INVENTADO', -(1_430 + index * 10), CULTURE),
      one(11, `LOJA INVENTADA ${100 + index}`, -(2_599 + index * 301), UNCATEGORIZED),
      one(12, `CAFE ${index} CENTRAL`, -(120 + index), EATING),
    ];
  });

/** The movements as they are at first; the tests change the categories as she does. */
export const history = (): Movement[] => [...checking(CHECKING), ...card(CARD)];

/** The rows of the file of an account, the newest first; in the one of a card what is spent is positive. */
export function rowsOfFile(all: readonly Movement[], account: string): Row[] {
  return all
    .filter((one) => one.account === account)
    .sort((one, other) => other.date.localeCompare(one.date))
    .map(({ date, description, cents }) => [
      date.split('-').reverse().join('-'),
      description,
      ((account === CARD ? -cents : cents) / 100).toFixed(2),
    ]);
}

const sum = (some: readonly Movement[]) => some.reduce((total, { cents }) => total + cents, 0);
const kindOf = ({ category, cents }: Movement): Kind => {
  const kind = KINDS[category]!;
  return kind === 'none' ? (cents < 0 ? 'spending' : 'income') : kind;
};
export const inMonth = (all: readonly Movement[], month: string, account?: string) =>
  all.filter((one) => one.date.startsWith(month) && (account === undefined || one.account === account));

/** The totals of a side by a name, the largest first. */
const by = (side: readonly Movement[], nameOf: (one: Movement) => string, sense: 1 | -1) =>
  [...new Set(side.map(nameOf))]
    .map((name) => {
      const those = side.filter((one) => nameOf(one) === name);
      return { name, count: those.length, cents: sense * sum(those) };
    })
    .sort((one, other) => other.cents - one.cents);

/** What went out by place, whatever its numbers; what is in no total apart. */
export const placesOf = (some: readonly Movement[]) =>
  by(
    some.filter((one) => kindOf(one) !== 'apart' && one.cents < 0),
    ({ description }) => description.replace(/\d+/g, '').replace(/ +/g, ' ').trim(),
    -1,
  );

/** What a report of these movements says, in cents. */
export function figuresOf(some: readonly Movement[]) {
  const of = (kind: Kind) => some.filter((one) => kindOf(one) === kind);
  const [spent, received] = [of('spending'), of('income')];
  const fixed = spent.filter(({ category }) => FIXED.includes(category));
  const waiting = some.filter(({ category }) => category === UNCATEGORIZED);
  return {
    income: sum(received),
    spending: -sum(spent),
    balance: sum(received) + sum(spent),
    fixed: -sum(fixed),
    other: sum(fixed) - sum(spent),
    spendingByCategory: by(spent, ({ category }) => category, -1),
    incomeByCategory: by(received, ({ category }) => category, 1),
    places: placesOf(some).slice(0, 10),
    uncategorized: { count: waiting.length, sum: sum(waiting) },
  };
}
/** What was spent in a category. */
export const spentIn = (some: readonly Movement[], category: string) =>
  -sum(some.filter((one) => one.category === category));

/** The bills with nothing on the card: those from before its first movement. */
export const billsWithoutPurchases = (all: readonly Movement[]) => {
  const first = all.filter(({ account }) => account === CARD).map(({ date }) => date).sort()[0]!;
  const bills = all.filter(({ account, category, date }) => account === CHECKING && category === BILL && date < first);
  return { count: bills.length, cents: -sum(bills), first };
};
