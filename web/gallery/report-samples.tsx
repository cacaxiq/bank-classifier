// "Relatório" and "Evolução", the real screens over invented answers, and their
// charts at the lengths they can have.
import { useState, type ReactNode } from 'react';
import { CategoryTotals, type CategoryTotalLine } from '../src/components/CategoryTotals';
import { MonthColumns, type MonthOfColumns } from '../src/components/MonthColumns';
import { Page } from '../src/components/Page';
import { Panel } from '../src/components/Panel';
import { Shell } from '../src/components/Shell';
import { formatCount, formatMoney, formatMonth } from '../src/format';
import { EvolutionScreen } from '../src/screens/EvolutionScreen';
import { ReportScreen } from '../src/screens/ReportScreen';
import { answerWith, type FakeData } from './fake-api';
import { CARD, CHECKING, daysOf, idOf, REPORT_CATEGORIES, reportsOver, rowsOf, stoppedAt, type Row } from './report-data';
import { wholeNavigation } from './samples';

const valueOf = (cents: number) => ({ cents, text: formatMoney(cents) });

/** The month `back` months before March 2026. */
const monthAt = (back: number) => {
  const at = 2026 * 12 + 2 - back;
  return `${Math.floor(at / 12)}-${String((at % 12) + 1).padStart(2, '0')}`;
};
/** In and out in euros, the oldest first. */
const monthsOf = (pairs: readonly (readonly [number, number])[]): MonthOfColumns[] =>
  pairs.map(([income, spending], index) => {
    const month = monthAt(pairs.length - 1 - index);
    return {
      month,
      name: formatMonth(month),
      values: [valueOf(Math.round(income * 100)), valueOf(Math.round(spending * 100))],
      difference: valueOf(Math.round((income - spending) * 100)),
    };
  });

const YEAR = monthsOf([
  [1512.4, 1204.18], [1512.4, 1388.02], [1540, 1622.9], [2987.2, 1710.44], [1512.4, 2466.31], [1512.4, 1190.07],
  [0, 0], [1512.4, 1254.6], [3022.8, 1980.15], [1512.4, 1466.29], [1575, 1320.88], [1575, 960.42],
]);
const LONG = monthsOf(
  Array.from({ length: 60 }, (_, index) => [
    1200 + index * 9 + (index % 12 === 8 ? 1200 : 0),
    900 + ((index * 137) % 700) + (index % 12 === 4 ? 900 : 0),
  ]),
);
const SAMPLES: readonly [heading: string, months: MonthOfColumns[]][] = [
  ['Um ano, com um mês sem movimentos', YEAR],
  ['Um mês', monthsOf([[1575, 960.42]])],
  ['Dois meses', monthsOf([[1575, 960.42], [1575, 1820.1]])],
  ['Sessenta meses', LONG],
  ['Tudo a zero', monthsOf(Array.from({ length: 12 }, () => [0, 0]))],
  ['Um total abaixo de zero', monthsOf([[1500, 1200], [1500, -340], [-120, 900], [1500, 1100]])],
  ['Sete algarismos', monthsOf([[9_812_345.67, 8_934_210.05], [7_812_345.67, 9_934_210.05], [9_999_999.99, 1.5]])],
];

export function MonthColumnsSample() {
  return (
    <Shell navigation={wholeNavigation}>
      <Page heading="Colunas por mês">
        {SAMPLES.map(([heading, months]) => (
          <Panel key={heading} heading={heading}>
            <MonthColumns
              label={`${heading}. Os valores estão na tabela a seguir.`}
              columns={[{ label: 'Receitas', mark: 'in' }, { label: 'Despesas', mark: 'out' }]}
              difference="Receitas menos despesas"
              months={months}
            />
          </Panel>
        ))}
        <Panel heading="Uma categoria">
          <MonthColumns
            label="Uma categoria. Os valores estão na tabela a seguir."
            columns={[{ label: 'Total de Supermercado', mark: 'out' }]}
            months={YEAR.map(({ month, name, values }) => ({ month, name, values: [values[1]!] }))}
          />
        </Panel>
        <Panel heading="Uma categoria de receitas">
          <MonthColumns
            label="Uma categoria de receitas. Os valores estão na tabela a seguir."
            columns={[{ label: 'Total de Salário', mark: 'in' }]}
            months={YEAR.map(({ month, name, values }) => ({ month, name, values: [values[0]!] }))}
          />
        </Panel>
      </Page>
    </Shell>
  );
}

const LONGEST = 'Despesas com a casa de férias e tudo o que ela precisa no ano';
const linesOf = (entries: readonly (readonly [string, number])[], extra: (index: number) => Partial<CategoryTotalLine>) =>
  entries.map(([name, euros], index): CategoryTotalLine => ({
    id: String(index),
    name,
    to: '/movimentos',
    total: formatMoney(Math.round(euros * 100)),
    size: euros / entries[0]![1],
    ...extra(index),
  }));

/** `CategoryTotals` in its other uses: without shares, and for places. */
function TotalsSample() {
  return (
    <Shell navigation={wholeNavigation}>
      <Page heading="Totais do relatório">
        <Panel heading="Onde gastou mais">
          <CategoryTotals
            side="spending"
            caption="Onde gastou mais"
            captionHidden
            headers={{ category: 'Grupo', count: 'N.º de movimentos', total: 'Total' }}
            empty="Não houve despesas neste mês."
            lines={linesOf(
              [
                ['RENDA DE CASA INVENTADA', 1_650_000],
                ['COMPRA CONTINENTE MATOSINHOS', 431.2],
                [`PAGAMENTO_SEM_QUEBRAS_${'ABCDEFGHIJ'.repeat(4)}`, 220.15],
                ['CAFE CENTRAL', 0.65],
              ],
              (index) => {
                const count = [1, 12, 1036, 1][index]!;
                return { count: { text: formatCount(count), unit: count === 1 ? 'movimento' : 'movimentos' } };
              },
            )}
          />
        </Panel>
        <Panel heading="Compromissos fixos">
          <CategoryTotals
            side="spending"
            caption="Categorias que são compromissos fixos"
            headers={{ category: 'Categoria', total: 'Total' }}
            empty="Não houve compromissos fixos neste mês."
            lines={linesOf([['Habitação', 650], [LONGEST, 98.4], ['Subscrições', 10.99]], () => ({ kind: 'spending' }))}
          />
        </Panel>
      </Page>
    </Shell>
  );
}

const REPORT_ACCOUNTS = [
  { id: CARD, name: 'Cartão', type: 'credit_card' as const },
  { id: CHECKING, name: 'Conta à ordem', type: 'checking' as const },
  { id: 'vazia', name: 'Cartão da casa', type: 'credit_card' as const },
].map((one) => ({ ...one, has_mapping: true, transaction_count: 100 }));

type Over = { rows?: Row[]; behind?: Parameters<typeof reportsOver>[1]; doubt?: Parameters<typeof reportsOver>[2]; mode?: FakeData['mode'] };
function Over({ rows = [], behind, doubt, mode, children }: Over & { children: ReactNode }) {
  // Before the screen asks for anything, and only once.
  useState(() =>
    answerWith({
      accounts: REPORT_ACCOUNTS.map((one) => ({ ...one, ...daysOf(rows, one.id) })),
      categories: REPORT_CATEGORIES,
      reports: reportsOver(rows, behind, doubt),
      mode,
    }),
  );
  return <Shell navigation={wholeNavigation}>{children}</Shell>;
}
const report = (data: Over, query = '') => ({
  path: `/relatorio${query}`,
  view: (
    <Over {...data}>
      <ReportScreen />
    </Over>
  ),
});
const evolution = (data: Over, query = '') => ({
  path: `/evolucao${query}`,
  view: (
    <Over {...data}>
      <EvolutionScreen />
    </Over>
  ),
});

const year = rowsOf(14, { without: [5] });
/** The last month goes to the 14th. */
const unfinished = rowsOf(12, { until: 14 });
/** A second card, begun two months after the first. */
const twoCards = rowsOf(12, { cardFrom: 5 }).flatMap((row) =>
  row.account === CARD && row.month >= '2026-01' && row.day > 10 ? [row, { ...row, account: 'vazia' }] : [row],
);
/** One card until September, and another from October on. */
const replacedCard = rowsOf(12).map((row) =>
  row.account === CARD && row.month >= '2025-10' ? { ...row, account: 'vazia' } : row,
);
/** A year of the checking account and four months of the card: before them, only its bills are there. */
const halfway = rowsOf(12, { cardFrom: 3 });
/** The card stopped on 24 January. */
const stopped = { rows: rowsOf(12, { cardUntil: 2 }), behind: [stoppedAt('credit_card', '2026-01-24', '2026-01')] };
/** The checking account stopped too, on 14 February; only a second card goes on. */
const bothStopped = {
  rows: rowsOf(12).flatMap((row) =>
    row.account === CARD
      ? [...(row.month < '2026-02' ? [row] : []), { ...row, account: 'vazia' }]
      : row.month < '2026-02' || (row.month === '2026-02' && row.day <= 14)
        ? [row]
        : [],
  ),
  behind: [...stopped.behind, stoppedAt('checking', '2026-02-14', '2026-02')],
};
/** One category that leaves the others behind, and months with nothing that comes in. */
const dwarfed = rowsOf(12).flatMap((row) =>
  row.kind === 'income' ? [] : [{ ...row, cents: row.category === 'Habitação' ? row.cents * 40 : row.cents }],
);
const followed = `?category_id=${idOf('Supermercado')}`;

export const reportViews = {
  report: report({ rows: year }),
  'report-halfway': report({ rows: halfway }, '?month=2025-10'),
  'report-dwarfed': report({ rows: dwarfed }),
  'report-one-month': report({ rows: rowsOf(1) }),
  'report-empty-month': report({ rows: year }, '?month=2025-10'),
  'report-empty-account': report({ rows: year }, '?account_id=vazia'),
  'report-none': report({}),
  'report-loading': report({ mode: 'loading' }),
  'report-failed': report({ mode: 'failed' }),
  evolution: evolution({ rows: year }),
  'evolution-category': evolution({ rows: year }, followed),
  'evolution-halfway': evolution({ rows: halfway }),
  'evolution-unfinished': evolution({ rows: unfinished }),
  'evolution-unfinished-category': evolution({ rows: unfinished }, followed),
  'evolution-halfway-category': evolution({ rows: halfway }, followed),
  'evolution-halfway-income': evolution({ rows: halfway }, `?category_id=${idOf('Salário')}`),
  'evolution-two-cards': evolution({ rows: twoCards, doubt: (month) => month <= '2026-01' }),
  'evolution-replaced-card': evolution({ rows: replacedCard }),
  'report-card-stopped': report(stopped, '?month=2026-02'),
  'evolution-card-stopped': evolution(stopped),
  'evolution-card-stopped-category': evolution(stopped, followed),
  'evolution-both-stopped': evolution(bothStopped),
  'evolution-dwarfed': evolution({ rows: dwarfed }),
  'evolution-one-month': evolution({ rows: rowsOf(1) }, followed),
  'evolution-two-months': evolution({ rows: rowsOf(2) }),
  'evolution-sixty': evolution({ rows: rowsOf(60) }, '?from=2021-04&to=2026-03'),
  'evolution-empty-account': evolution({ rows: year }, '?account_id=vazia'),
  'evolution-none': evolution({}),
  'evolution-loading': evolution({ mode: 'loading' }),
  'evolution-failed': evolution({ mode: 'failed' }),
  'report-totals': { path: '/relatorio', view: <TotalsSample /> },
  'month-columns': { path: '/evolucao', view: <MonthColumnsSample /> },
};
