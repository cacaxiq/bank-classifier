// "Regras" and "Histórico", the real screens over invented answers.
import { useState, type ReactNode } from 'react';
import type { Category, Import, Rule, RuleDirection } from '../src/api/client';
import { Shell } from '../src/components/Shell';
import { HistoryScreen } from '../src/screens/HistoryScreen';
import { RulesScreen } from '../src/screens/RulesScreen';
import { answerWith, type FakeData } from './fake-api';
import { wholeNavigation } from './samples';

const CATEGORIES: Category[] = (
  [
    ['Comissões bancárias', 'spending'],
    ['Contas da casa', 'spending'],
    ['Lazer e cultura', 'spending'],
    ['Levantamentos', 'spending'],
    ['Restauração', 'spending'],
    ['Saúde', 'spending'],
    ['Subscrições', 'spending'],
    ['Supermercado', 'spending'],
    ['Transportes e combustível', 'spending'],
    ['Reembolsos', 'income'],
    ['Salário', 'income'],
    ['Pagamento do cartão de crédito', 'internal_transfer'],
    ['Transferência entre contas próprias', 'internal_transfer'],
    ['Por categorizar', 'uncategorized'],
  ] as const
).map(([name, kind]) => ({
  id: name,
  name,
  kind,
  fixed_commitment: false,
  is_system: kind === 'uncategorized',
  transaction_count: 0,
  rule_count: 0,
}));

type Entry = [text: string, category: string, direction: RuleDirection, decided: number];
const STARTING: Entry[] = [
  ['CONTINENTE', 'Supermercado', 'out', 42],
  ['PINGO DOCE', 'Supermercado', 'out', 17],
  ['LIDL', 'Supermercado', 'out', 0],
  ['VIAVERDE', 'Transportes e combustível', 'out', 23],
  ['ORDENADO', 'Salário', 'in', 12],
  ['PAGAMENTO CARTAO DE CREDITO', 'Pagamento do cartão de crédito', 'out', 11],
  ['LEV ATM', 'Levantamentos', 'out', 9],
  ['COM.MAN.CONTA', 'Comissões bancárias', 'out', 12],
  ['IMPOSTO SELO', 'Comissões bancárias', 'out', 31],
  ['FARMACIA', 'Saúde', 'out', 6],
  ['RESTAURANTE', 'Restauração', 'out', 14],
  ['REEMBOLSO', 'Reembolsos', 'in', 1],
];
const OWN: Entry[] = [
  ['GINASIO INVENTADO', 'Lazer e cultura', 'out', 13],
  ['CONTINENTE COMBUSTIVEL', 'Transportes e combustível', 'out', 0],
  ['TRF P/ NOME INVENTADO', 'Transferência entre contas próprias', 'both', 1036],
  [`PAGAMENTO_SEM_QUEBRAS_${'ABCDEFGHIJ'.repeat(8)}`.slice(0, 100), 'Contas da casa', 'out', 1],
];
const rulesOf = (entries: readonly Entry[], origin: Rule['origin'], from: number): Rule[] =>
  entries.map(([text, category, direction, decided], index) => ({
    id: `${origin}-${from + index}`,
    text,
    direction,
    category_id: category,
    category_name: category,
    origin,
    sequence: from + index,
    decided_count: decided,
  }));
const starting = rulesOf(STARTING, 'starting', 1);
const RULES = [...starting, ...rulesOf(OWN, 'own', starting.length + 1)];
const MANY = [
  ...starting,
  ...rulesOf(
    Array.from({ length: 220 }, (_, index): Entry => {
      const [, category, direction] = STARTING[index % STARTING.length]!;
      return [`LOJA INVENTADA ${String(index + 1).padStart(3, '0')}`, category, direction, (index * 7) % 23];
    }),
    'own',
    starting.length + 1,
  ),
];

type Upload = [file: string, account: string, day: string, added: number, skipped: number, rejected: number];
const UPLOADS: Upload[] = [
  ['dezembro.csv', 'Conta à ordem CGD', '2026-12-26T18:42:00', 48, 0, 0],
  ['novembro_e_dezembro.csv', 'Conta à ordem CGD', '2026-12-02T09:07:00', 51, 37, 2],
  ['novembro.csv', 'Conta à ordem CGD', '2026-11-30T21:15:00', 0, 37, 0],
  [
    'Movimentos_da_conta_à_ordem_de_01-01-2026_a_31-10-2026_exportado_de_novo (2).csv',
    'Conta da casa, com um nome bastante comprido',
    '2026-11-01T08:00:00',
    1036,
    112,
    14,
  ],
  ['um-só.csv', 'Conta da casa', '2026-10-05T12:30:00', 1, 0, 0],
];
const importsOf = (uploads: readonly Upload[]): Import[] =>
  uploads.map(([file_name, account_name, day, added, skipped, rejected], index) => ({
    id: String(index),
    account_id: account_name,
    account_name,
    file_name,
    imported_at: new Date(day).toISOString(),
    added_count: added,
    skipped_count: skipped,
    rejected_count: rejected,
    transaction_count: added,
  }));

const HELD = [
  { rule_id: 'a', text: 'GINASIO', category_id: 'Saúde', category_name: 'Saúde', transaction_count: 12 },
  { rule_id: 'b', text: 'INVENTADO', category_id: 'Subscrições', category_name: 'Subscrições', transaction_count: 1 },
];

function Over({ data, children }: { data: FakeData; children: ReactNode }) {
  // Before the screen asks for anything, and only once.
  useState(() => answerWith({ categories: CATEGORIES, ...data }));
  return <Shell navigation={wholeNavigation}>{children}</Shell>;
}
const Rules = (data: FakeData) => (
  <Over data={data}>
    <RulesScreen />
  </Over>
);
const History = (data: FakeData) => (
  <Over data={data}>
    <HistoryScreen />
  </Over>
);

export const undoViews = {
  rules: { path: '/regras', view: <Rules rules={RULES} /> },
  'rules-none-own': { path: '/regras', view: <Rules rules={starting} /> },
  'rules-many': { path: '/regras', view: <Rules rules={MANY} /> },
  'rules-none': { path: '/regras', view: <Rules rules={[]} /> },
  'rules-held-back': { path: '/regras', view: <Rules rules={RULES} heldBack={HELD} /> },
  'rules-left': {
    path: '/regras',
    view: (
      <Rules
        rules={RULES}
        left={{
          transaction_count: 14,
          examples: [
            { description: 'COMPRA 4821 GINASIO INVENTADO', count: 4 },
            { description: `COMPRA 1234 GINASIO INVENTADO COM UM NOME MUITO COMPRIDO ${'E_SEM_QUEBRAS_'.repeat(6)}`, count: 2 },
            { description: 'DD GINASIO INVENTADO MENSALIDADE', count: 1 },
            { description: 'PAG 9876 GINASIO INVENTADO LOJA', count: 1 },
            { description: 'REEMBOLSO GINASIO INVENTADO', count: 1 },
          ],
        }}
      />
    ),
  },
  'rules-refused': { path: '/regras', view: <Rules rules={RULES} mode="failing" /> },
  'rules-loading': { path: '/regras', view: <Rules mode="loading" /> },
  'rules-failed': { path: '/regras', view: <Rules mode="failed" /> },
  history: { path: '/historico', view: <History imports={importsOf(UPLOADS)} /> },
  'history-many': {
    path: '/historico',
    view: (
      <History
        imports={importsOf(Array.from({ length: 51 }, (_, index) => UPLOADS[index % 2]!))}
      />
    ),
  },
  'history-none': { path: '/historico', view: <History /> },
  'history-refused': { path: '/historico', view: <History imports={importsOf(UPLOADS)} mode="failing" /> },
  'history-loading': { path: '/historico', view: <History mode="loading" /> },
  'history-failed': { path: '/historico', view: <History mode="failed" /> },
};
