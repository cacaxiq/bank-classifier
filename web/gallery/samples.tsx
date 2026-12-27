// Compositions of the real components with invented data, to judge the whole.
import type { Account } from '../src/api/client';
import { Amount, type Direction } from '../src/components/Amount';
import { Category } from '../src/components/Category';
import { navigation } from '../src/components/navigation';
import { Shell } from '../src/components/Shell';
import { Table } from '../src/components/Table';
import { AccountsScreen } from '../src/screens/AccountsScreen';
import { firstRunAfter } from '../src/screens/deleted';
import { FirstRunScreen } from '../src/screens/FirstRunScreen';
import { SettingsScreen } from '../src/screens/SettingsScreen';
import { answerWith, type FakeData } from './fake-api';

/** The navigation as it will be once every screen exists. */
export const wholeNavigation = navigation.map((group) => ({
  ...group,
  entries: group.entries.map((entry) => ({ ...entry, ready: true })),
}));

export const FirstRunSample = () => (
  <Shell>
    <FirstRunScreen onCreated={() => {}} />
  </Shell>
);

export const account = (id: string, name: string, more: Partial<Account> = {}): Account => ({
  id,
  name,
  type: 'checking',
  has_mapping: false,
  transaction_count: 0,
  ...more,
});
export const ACCOUNTS: readonly Account[] = [
  account('2', 'Cartão Millennium', { type: 'credit_card', has_mapping: true, transaction_count: 146 }),
  account('1', 'Conta à ordem CGD', { has_mapping: true, transaction_count: 1_388 }),
  account('3', 'Conta da casa', { transaction_count: 0 }),
  account('4', 'Cartão da empresa com um nome muito comprido e_sem_quebras_ABCDEFGHIJABCDEFGHIJ', {
    type: 'credit_card',
    transaction_count: 12,
  }),
];

/** The answers come from `answerWith`, which also creates. */
export function AccountsSample({ accounts, mode }: { accounts: readonly Account[] } & Pick<FakeData, 'mode'>) {
  answerWith({ accounts: [...accounts], mode });
  return (
    <Shell navigation={wholeNavigation}>
      <AccountsScreen />
    </Shell>
  );
}

/** "Definições", over the folder given. */
export function SettingsSample({ storage, mode }: Pick<FakeData, 'storage' | 'mode'>) {
  answerWith({ storage, mode });
  return (
    <Shell navigation={wholeNavigation}>
      <SettingsScreen />
    </Shell>
  );
}
/** What the visit to the start brings after everything was deleted. */
export const AFTER_DELETION = { pathname: '/', state: firstRunAfter('everything') };

type Kind = Parameters<typeof Category>[0]['kind'];
type Sample = readonly [
  date: string,
  description: string,
  amount: string,
  direction: Direction,
  category: string,
  kind: Kind,
];
export const TRANSACTIONS: readonly Sample[] = [
  ['30/03/2026', 'TRF ORDENADO EMPRESA X', '1 500,00 €', 'in', 'Salário', 'income'],
  ['28/03/2026', 'COMPRA CONTINENTE MATOSINHOS', '-45,10 €', 'out', 'Supermercado', 'spending'],
  ['27/03/2026', 'DD EDP COMERCIAL', '-61,84 €', 'out', 'Contas da casa', 'spending'],
  ['25/03/2026', 'PAGAMENTO CARTAO CREDITO', '-300,00 €', 'out', 'Pagamento do cartão de crédito', 'internal_transfer'],
  ['22/03/2026', 'TRF MB WAY P/ NOME INVENTADO', '-12,50 €', 'out', 'Por categorizar', 'uncategorized'],
  ['20/03/2026', 'CAFE CENTRAL', '-1,20 €', 'out', 'Restauração', 'spending'],
  ['18/03/2026', 'REEMBOLSO LOJA INVENTADA', '20,00 €', 'in', 'Reembolsos', 'income'],
  ['02/03/2026', 'CONDOMINIO EDIFICIO SOL', '-1 038,75 €', 'out', 'Habitação', 'spending'],
];

export const NBSP = (text: string) => text.replaceAll(' ', '\u00a0');

export function TransactionsTable({ caption = 'Lista de movimentos', loading = false }) {
  return (
    <Table
      caption={caption}
      narrow="brief"
      rows={TRANSACTIONS}
      loading={loading}
      rowKey={([date, description]) => date + description}
      columns={[
        { key: 'date', header: 'Data', align: 'fit', cell: ([date]) => date },
        { key: 'description', header: 'Descrição', rowHeader: true, cell: (row) => row[1] },
        {
          key: 'amount',
          header: 'Montante',
          align: 'end',
          cell: (row) => <Amount text={NBSP(row[2])} direction={row[3]} />,
        },
        { key: 'category', header: 'Categoria', cell: (row) => <Category name={row[4]} kind={row[5]} /> },
      ]}
    />
  );
}
