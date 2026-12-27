// Two years of two accounts, with the sizes the PRD names, invented here: the
// figures expected of each screen are added up from the same rows.

export const ACCOUNTS = [
  { name: 'Conta à ordem inventada', type: 'checking', rows: 12_000 },
  { name: 'Cartão inventado', type: 'credit_card', rows: 8_000 },
] as const;
export const MOVEMENTS = 20_000;
export const RULES = 200;
export const IMPORTED_ROWS = 5_000;

const pad = (number: number) => String(number).padStart(2, '0');
/** `2026-03` and the months before it, the oldest first. */
const monthsBack = (count: number) =>
  Array.from({ length: count }, (_, index) => {
    const at = 2026 * 12 + 2 - (count - 1 - index);
    return `${Math.floor(at / 12)}-${pad((at % 12) + 1)}`;
  });
export const MONTHS = monthsBack(24);
/** The first of the longest range that "Evolução" compares: one movement makes it a month that can be chosen. */
export const LONGEST = monthsBack(60);

/** 400 places told apart by letters, because a number does not make another place. */
const SYLLABLES = ['ba', 'ce', 'di', 'fo', 'gu', 'la', 'me', 'ni', 'po', 'ru', 'sa', 'te', 'vi', 'xo', 'zu', 'bre', 'cla', 'dro', 'fli', 'gre'];
const PLACES = Array.from({ length: 400 }, (_, index) =>
  `${SYLLABLES[index % 20]}${SYLLABLES[Math.floor(index / 20)]}rinel`.toUpperCase(),
);
/** What each rule of hers looks for: half of the places. */
export const RULE_TEXTS = PLACES.slice(0, RULES);

type Movement = { date: string; description: string; cents: number };
const movement = (index: number, month: string): Movement => {
  const isIn = index % 40 === 0;
  return {
    date: `${pad((index % 28) + 1)}-${month.slice(5)}-${month.slice(0, 4)}`,
    description: isIn ? `RECEBIDO ${index} DE ALGUEM INVENTADO` : `COMPRA ${index} ${PLACES[(index * 7) % PLACES.length]}`,
    cents: isIn ? 200_000 + (index % 977) : -(100 + ((index * 37) % 9_000)),
  };
};
/** One movement of the total is of the oldest month; the others are spread by the 24. */
export const movementsOf = (account: number): Movement[] => {
  const { rows } = ACCOUNTS[account]!;
  const from = account * 100_000;
  return Array.from({ length: rows }, (_, index) =>
    movement(from + index, account === 0 && index === 0 ? LONGEST[0]! : MONTHS[index % MONTHS.length]!),
  );
};
/** 5 000 more, of a month that has none yet. */
export const moreMovements = (): Movement[] =>
  Array.from({ length: IMPORTED_ROWS }, (_, index) => movement(500_000 + index, '2026-04'));

/** A file as a bank writes it; the one of a card has its purchases without a sign. */
export const fileOf = (movements: readonly Movement[], card = false) =>
  new TextEncoder().encode(
    ['Data;Descrição;Montante', ...movements.map(({ date, description, cents }) => `${date};${description};${((card ? -cents : cents) / 100).toFixed(2)}`)].join('\r\n'),
  );

const sum = (some: readonly Movement[]) => some.reduce((total, { cents }) => total + cents, 0);
export function totalsOf(some: readonly Movement[]) {
  const [out, into] = [some.filter(({ cents }) => cents < 0), some.filter(({ cents }) => cents > 0)];
  return { income: sum(into), spending: -sum(out), balance: sum(some) };
}
export const ofMonth = (some: readonly Movement[], month: string) =>
  some.filter(({ date }) => date.endsWith(`${month.slice(5)}-${month.slice(0, 4)}`));
/** The place with the largest total, and how many places there are. */
export function placesOf(some: readonly Movement[]) {
  const totals = new Map<string, number>();
  for (const { description, cents } of some.filter((one) => one.cents < 0)) {
    const name = description.replace(/\d+ /g, '');
    totals.set(name, (totals.get(name) ?? 0) - cents);
  }
  const [largest] = [...totals].sort(([, one], [, other]) => other - one);
  return { count: totals.size, largest: { name: largest![0], cents: largest![1] } };
}
