// "Categorias", the real screen over invented answers.
import { useState } from 'react';
import type { Category, Rule } from '../src/api/client';
import { Shell } from '../src/components/Shell';
import { CategoriesScreen } from '../src/screens/CategoriesScreen';
import { answerWith, type FakeData } from './fake-api';
import { wholeNavigation } from './samples';

type Entry = readonly [name: string, kind: Category['kind'], transactions: number, fixed?: 'fixed'];
/** Those the product comes with, with the movements of a year. */
const STARTING: readonly Entry[] = [
  ['Comissões bancárias', 'spending', 43],
  ['Compras', 'spending', 118],
  ['Contas da casa', 'spending', 47, 'fixed'],
  ['Educação', 'spending', 0],
  ['Habitação', 'spending', 12, 'fixed'],
  ['Impostos e Estado', 'spending', 4],
  ['Juros e rendimentos', 'income', 1],
  ['Lazer e cultura', 'spending', 61],
  ['Levantamentos', 'spending', 19],
  ['Outras despesas', 'spending', 0],
  ['Outras receitas', 'income', 3],
  ['Pagamento do cartão de crédito', 'internal_transfer', 12],
  ['Pensões e prestações sociais', 'income', 0],
  ['Por categorizar', 'uncategorized', 87],
  ['Prestações e créditos', 'spending', 12, 'fixed'],
  ['Reembolsos', 'income', 6],
  ['Restauração', 'spending', 204],
  ['Salário', 'income', 14],
  ['Saúde', 'spending', 28],
  ['Seguros', 'spending', 5, 'fixed'],
  ['Subscrições', 'spending', 36, 'fixed'],
  ['Supermercado', 'spending', 1036],
  ['Transferência entre contas próprias', 'internal_transfer', 9],
  ['Transferências enviadas', 'spending', 22],
  ['Transferências recebidas', 'income', 8],
  ['Transportes e combustível', 'spending', 96],
  ['Viagens', 'spending', 0],
];
/** As long as a name can be: with words, and in one piece. */
const OWN: readonly Entry[] = [
  ['Explicações, atividades e material escolar das duas crianças', 'spending', 17],
  [`SemEspaços_${'ABCDEFGHIJ'.repeat(5)}`.slice(0, 60), 'income', 1],
];
const RULES: Readonly<Record<string, readonly string[]>> = {
  Supermercado: [
    'CONTINENTE', 'PINGO DOCE', 'LIDL', 'MERCADONA', 'AUCHAN', 'ALDI', 'INTERMARCHE', 'MINIPRECO',
    `LOJA_SEM_QUEBRAS_${'ABCDEFGHIJ'.repeat(9)}`.slice(0, 100), 'MERCEARIA INVENTADA', 'TALHO INVENTADO', 'PADARIA INVENTADA',
  ],
  Seguros: ['SEGURO'],
  'Pagamento do cartão de crédito': ['PAGAMENTO CARTAO CREDITO', 'NO CARTAO DE CREDITO'],
  Viagens: ['AGENCIA INVENTADA', 'HOTEL INVENTADO'],
};
const rulesOf = (category: string): Rule[] =>
  (RULES[category] ?? []).map((text, index) => ({
    id: `${category}-${index}`,
    text,
    direction: 'out',
    category_id: category,
    category_name: category,
    origin: 'starting',
    sequence: index + 1,
    decided_count: 7,
  }));
const categoriesOf = (entries: readonly Entry[]): Category[] =>
  entries.map(([name, kind, transaction_count, fixed]) => ({
    id: name,
    name,
    kind,
    fixed_commitment: fixed === 'fixed',
    is_system: kind === 'uncategorized',
    transaction_count,
    rule_count: RULES[name]?.length ?? 0,
  }));

function Categories(data: FakeData) {
  // Before the screen asks for anything, and only once.
  useState(() => answerWith({ rules: Object.keys(RULES).flatMap(rulesOf), ...data }));
  return (
    <Shell navigation={wholeNavigation}>
      <CategoriesScreen />
    </Shell>
  );
}

const all = categoriesOf([...STARTING, ...OWN].sort(([one], [other]) => one.localeCompare(other, 'pt')));
const path = '/categorias';
export const categoryViews = {
  categories: { path, view: <Categories categories={all} /> },
  'categories-few': {
    path,
    view: <Categories categories={all.filter(({ kind, name }) => kind === 'uncategorized' || name === 'Compras')} />,
  },
  'categories-refused': { path, view: <Categories categories={all} mode="failing" /> },
  'categories-loading': { path, view: <Categories mode="loading" /> },
  'categories-failed': { path, view: <Categories mode="failed" /> },
};
