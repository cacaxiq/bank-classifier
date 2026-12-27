// The screen "Movimentos" with invented movements and nothing behind it. The
// summary is added up here from the same movements, so the two always agree.
import { useState, type ReactNode } from 'react';
import type {
  Category,
  CategoryTotal,
  HeldBack,
  RuleOutcome,
  RulePreview,
  Summary,
  Transaction,
  TransactionPage,
} from '../src/api/client';
import { ButtonLink } from '../src/components/Button';
import { Message } from '../src/components/Message';
import { Page } from '../src/components/Page';
import { EmptyState, Panel } from '../src/components/Panel';
import { Shell } from '../src/components/Shell';
import { messages } from '../src/messages';
import { RuleCreatedMessage } from '../src/screens/rules/RuleCreatedMessage';
import { RuleDialog } from '../src/screens/rules/RuleDialog';
import type { CardPurchases } from '../src/screens/transactions/InternalTransfers';
import { SummaryPanel } from '../src/screens/transactions/SummaryPanel';
import { TransactionsPanel } from '../src/screens/transactions/TransactionsPanel';
import { answerWith } from './fake-api';
import { ACCOUNTS, wholeNavigation } from './samples';
import type { Limits } from '../src/screens/transactions/address';
import { AccountFilter } from '../src/screens/transactions/AccountFilter';

const copy = messages.transactions;
const nothing = () => {};
const LIMIT = 50;
const UNCATEGORIZED = 'Por categorizar';

const LONG =
  'TRF P/ NOME INVENTADO REFERENTE A UMA DESCRICAO MUITO COMPRIDA QUE UM BANCO PODE ESCREVER_SEM_QUEBRAS_' +
  'ABCDEFGHIJ'.repeat(14);

type Kind = Transaction['category_kind'];
type Entry = [day: number, description: string, cents: number, category: string, kind: Kind];
const MONTH: Entry[] = [
  [30, 'TRF ORDENADO EMPRESA X', 150000, 'Salário', 'income'],
  [29, 'COMPRA CONTINENTE MATOSINHOS', -8310, 'Supermercado', 'spending'],
  [28, 'COMPRA 4821 GINASIO INVENTADO', -2990, UNCATEGORIZED, 'uncategorized'],
  [27, 'DD ELETRICIDADE INVENTADA', -6184, 'Contas da casa', 'spending'],
  [26, 'PAG BXVAL- 0000 VIAVERDE', -1845, 'Transportes e combustível', 'spending'],
  [25, 'VIS PAGAMENTO CARTAO DE CREDITO', -30000, 'Pagamento do cartão de crédito', 'internal_transfer'],
  [24, LONG, -4500, UNCATEGORIZED, 'uncategorized'],
  [23, 'CAFE CENTRAL', -120, 'Restauração', 'spending'],
  [22, 'TRF MB WAY P/ NOME INVENTADO', -1250, UNCATEGORIZED, 'uncategorized'],
  [21, 'RESTAURANTE DE LADO NENHUM', -3480, 'Restauração', 'spending'],
  [20, 'COMPRA CONTINENTE MATOSINHOS', -4510, 'Supermercado', 'spending'],
  [19, 'FARMÁCIA SÃO JOÃO', -1245, 'Saúde', 'spending'],
  [18, 'REEMBOLSO LOJA INVENTADA', 2000, 'Reembolsos', 'income'],
  [17, 'LEV ATM 0000 RUA INVENTADA', -4000, 'Levantamentos', 'spending'],
  [16, 'CINEMA INVENTADO', -1430, 'Lazer e cultura', 'spending'],
  [15, 'TRF MB WAY DE NOME INVENTADO', 1500, UNCATEGORIZED, 'uncategorized'],
  [14, 'SEGURO AUTOMOVEL INVENTADO', -2790, 'Seguros', 'spending'],
  [13, 'COM.MAN.CONTA PACOTE', -520, 'Comissões bancárias', 'spending'],
  [12, 'IMPOSTO SELO', -21, 'Comissões bancárias', 'spending'],
  [9, 'STREAMING INVENTADO', -1099, 'Subscrições', 'spending'],
  [5, 'COMPRA 0000 LOJA INVENTADA', -5990, UNCATEGORIZED, 'uncategorized'],
  [3, 'POSTO DE COMBUSTIVEL INVENTADO', -5500, 'Transportes e combustível', 'spending'],
  [2, 'RENDA DE CASA INVENTADA', -65000, 'Habitação', 'spending'],
];

/** The month of the card: what was bought, a refund, and the bill settled. */
const CARD: Entry[] = [
  [28, 'COMPRA 0000 LIVRARIA INVENTADA', -3450, 'Lazer e cultura', 'spending'],
  [23, 'RESTAURANTE DE LADO NENHUM', -4210, 'Restauração', 'spending'],
  [21, 'DEVOLUCAO LOJA INVENTADA', 2000, 'Lazer e cultura', 'spending'],
  [12, 'PAGAMENTO CARTAO DE CREDITO', 30000, 'Pagamento do cartão de crédito', 'internal_transfer'],
  [8, 'SUPERMERCADO INVENTADO', -7725, 'Supermercado', 'spending'],
];

/** The same month again and again, with amounts that move a little. */
function movements(months: number, times: number, entries = MONTH, account = ACCOUNTS[1]!): Transaction[] {
  return Array.from({ length: months }, (_, back) => String(12 - back).padStart(2, '0')).flatMap((month, back) =>
    entries.flatMap(([day, description, cents, category, kind]) =>
      Array.from({ length: kind === 'spending' && cents > -9000 ? times : 1 }, (_, index) => {
        const amount = Math.round(cents * (1 + ((back * 7 + index * 3) % 5) / 10));
        return {
          id: `${account.id}-${month}-${day}-${description}-${index}`,
          account_id: account.id,
          account_name: account.name,
          import_id: '1',
          movement_date: `2026-${month}-${String(day).padStart(2, '0')}`,
          description,
          amount_cents: amount,
          direction: amount < 0 ? 'out' : 'in',
          category_id: category,
          category_name: category,
          category_kind: kind,
          source: kind === 'uncategorized' ? 'default' : 'rule',
        } satisfies Transaction;
      }),
    ),
  );
}

function sideOf(items: readonly Transaction[], sign: 1 | -1): CategoryTotal[] {
  const totals = new Map<string, { cents: number; count: number; kind: Kind }>();
  for (const { category_name, category_kind: kind, amount_cents } of items) {
    const { cents, count } = totals.get(category_name) ?? { cents: 0, count: 0 };
    totals.set(category_name, { cents: cents + sign * amount_cents, count: count + 1, kind });
  }
  const whole = [...totals.values()].reduce((sum, { cents }) => sum + cents, 0);
  return [...totals]
    .map(([name, { cents, count, kind }]) => ({
      category_id: name,
      category_kind: kind,
      category_name: name,
      total_cents: cents,
      share_basis_points: Math.round((cents * 10_000) / whole),
      transaction_count: count,
      fixed_commitment: false,
    }))
    .sort((one, other) => other.total_cents - one.total_cents);
}

const sum = (items: readonly Transaction[]) => items.reduce((total, { amount_cents }) => total + amount_cents, 0);

function summaryOf(items: readonly Transaction[]): Summary {
  const part = (kind: Kind, direction: 'in' | 'out') =>
    items.filter((item) => item.category_kind === kind && item.direction === direction);
  const income = [...items.filter((item) => item.category_kind === 'income'), ...part('uncategorized', 'in')];
  const spending = [...items.filter((item) => item.category_kind === 'spending'), ...part('uncategorized', 'out')];
  const apart = (kind: Kind) => ({
    transaction_count: part(kind, 'in').length + part(kind, 'out').length,
    in_cents: sum(part(kind, 'in')),
    out_cents: -sum(part(kind, 'out')),
  });
  const dates = items.map(({ movement_date }) => movement_date).sort();
  return {
    first_movement_date: dates[0],
    last_movement_date: dates.at(-1),
    accounts_behind: [],
    income_cents: sum(income),
    spending_cents: -sum(spending),
    balance_cents: sum(income) + sum(spending),
    income_by_category: sideOf(income, 1),
    spending_by_category: sideOf(spending, -1),
    fixed_commitments_cents: 0,
    other_spending_cents: -sum(spending),
    internal_transfers: apart('internal_transfer'),
    uncategorized: apart('uncategorized'),
    top_spending_groups: [],
  };
}

/** The categories a movement can change to, some without any movement. */
const CATEGORIES: Category[] = [
  ...new Map<string, Kind>([
    ...MONTH.map(([, , , name, kind]) => [name, kind] as const),
    ['Educação', 'spending'],
    ['Outros rendimentos', 'income'],
    ['Transferência entre contas próprias', 'internal_transfer'],
  ]),
]
  .map(([name, kind]) => ({
    id: name,
    name,
    kind,
    fixed_commitment: false,
    is_system: kind === 'uncategorized',
    transaction_count: 0,
    rule_count: 0,
  }))
  .sort((one, other) => one.name.localeCompare(other.name, 'pt'));

const pageOf = (items: readonly Transaction[], offset: number): TransactionPage & { offset: number } => ({
  items: items.slice(offset, offset + LIMIT),
  total_count: items.length,
  sum_cents: sum(items),
  offset,
});

const importFile = (
  <ButtonLink to="/importar" icon="upload">
    {copy.import}
  </ButtonLink>
);

function Screen({
  items,
  offset = 0,
  failed = false,
  only,
  account,
  cardPurchases = 'missing',
  older,
  limits,
  groupName,
  groupGone,
  saving,
  notice,
  children,
}: {
  /** Undefined while loading. */
  items?: readonly Transaction[];
  offset?: number;
  failed?: boolean;
  /** The category the list is limited to. */
  only?: string;
  account?: string;
  cardPurchases?: CardPurchases;
  older?: Summary['older_card_payments'];
  /** Behind a figure of the report: the items are already those. */
  limits?: Limits;
  groupName?: string;
  groupGone?: boolean;
  saving?: Record<string, string>;
  notice?: ReactNode;
  children?: ReactNode;
}) {
  const ofAccount = items?.filter(({ account_id }) => account === undefined || account_id === account);
  const shown = ofAccount?.filter(({ category_id }) => only === undefined || category_id === only);
  return (
    <Shell navigation={wholeNavigation}>
      <Page heading={copy.title} actions={importFile}>
        <AccountFilter accounts={ACCOUNTS} accountId={account} onChoose={nothing} />
        {!limits && (
          <SummaryPanel
            summary={ofAccount && { ...summaryOf(ofAccount), older_card_payments: older }}
            accountId={account}
            cardPurchases={cardPurchases}
          />
        )}
        <TransactionsPanel
          page={
            shown && {
              ...pageOf(shown, offset),
              met: new Set(),
              changed: false,
              more: false,
              visit: shown,
              asOf: 0,
              categoryId: only,
              accountId: account,
              ...limits,
              groupName,
              groupGone,
              order: only === UNCATEGORIZED ? 'most_repeated' : undefined,
            }
          }
          limit={LIMIT}
          limits={{ categoryId: only, accountId: account, ...limits }}
          accounts={ACCOUNTS}
          categories={items && CATEGORIES}
          saving={saving}
          notice={notice}
          onCorrect={nothing}
          asking={!items}
          failed={failed}
          onRetry={nothing}
          onTurn={nothing}
          order="most_repeated"
          onOrder={nothing}
          onAskRule={nothing}
        />
        {children}
      </Page>
    </Shell>
  );
}

export const MonthSample = () => <Screen items={movements(1, 2).slice(0, 45)} />;
const WITH_CARD = [...movements(2, 1), ...movements(1, 1, CARD, ACCOUNTS[0])].sort((one, other) =>
  other.movement_date.localeCompare(one.movement_date),
);
/** The card begins after the checking account, as banks export less of it. */
const OLDER = {
  card_account_id: '2',
  card_account_name: ACCOUNTS[0]!.name,
  card_first_movement_date: '2026-12-08',
  transaction_count: 1,
  total_cents: 36_000,
};
export const CardSample = () => <Screen items={WITH_CARD} cardPurchases="there" older={OLDER} />;
export const CardAccountSample = () => <Screen items={WITH_CARD} cardPurchases="there" account="2" />;
export const EmptyAccountSample = () => <Screen items={WITH_CARD} cardPurchases="there" account="3" />;
/** Behind a figure of the report. */
const DECEMBER = { from: '2026-12', to: '2026-12' };
export const BehindCategorySample = () => (
  <Screen items={movements(1, 1).filter(({ category_kind }) => category_kind === 'spending')} account="1" limits={{ ...DECEMBER, countedAs: 'spending' }} />
);
export const BehindGroupSample = () => (
  <Screen
    items={movements(1, 1).filter(({ description }) => description === LONG)}
    limits={{ ...DECEMBER, direction: 'out', countedAs: 'counted', groupId: 'g' }}
    groupName={LONG}
  />
);
export const GroupGoneSample = () => <Screen items={[]} limits={{ ...DECEMBER, groupId: 'g' }} groupGone />;
/** Not sure of which card the bills are. */
export const AnyCardSample = () => (
  <Screen items={WITH_CARD} cardPurchases="there" older={{ transaction_count: 8, total_cents: 288_000 }} />
);
export const YearSample = () => <Screen items={movements(12, 3)} offset={50} />;
export const UncategorizedSample = () => (
  <Screen
    items={movements(
      1,
      1,
      MONTH.map(([day, description, cents, category, kind], index) =>
        index % 5 === 0
          ? [day, description, cents, category, kind]
          : [day, description, cents, UNCATEGORIZED, 'uncategorized'],
      ),
    )}
  />
);
export const LoadingSample = () => <Screen />;
export const FailedPageSample = () => <Screen items={movements(3, 2)} failed />;
export const NoTransactionsSample = () => (
  <Shell navigation={wholeNavigation}>
    <Page heading={copy.title}>
      <Panel>
        <EmptyState action={importFile}>{copy.empty}</EmptyState>
      </Panel>
    </Page>
  </Shell>
);

/** Some of a month set by hand, one of them on its way. */
const LEISURE = {
  category_id: 'Lazer e cultura',
  category_name: 'Lazer e cultura',
  category_kind: 'spending',
  source: 'manual',
} as const;
const corrected = movements(1, 1).map((item, index) =>
  item.category_kind === 'uncategorized' && index % 2 === 0 ? { ...item, ...LEISURE } : item,
);
const held = (text: string, category: string, count: number): HeldBack => ({
  rule_id: text,
  text,
  category_id: category,
  category_name: category,
  transaction_count: count,
});
const HELD = [held('GINASIO', 'Saúde', 12), held('INVENTADO', 'Subscrições', 1)];
const previewOf = (
  applies: number,
  held_back: HeldBack[] = [],
  examples: RulePreview['examples'] = [],
): RulePreview => ({
  examples,
  match_count: applies + held_back.reduce((total, { transaction_count }) => total + transaction_count, 0),
  applies_count: applies,
  held_back,
});

const outcomeOf = (changed_count: number, held_back: HeldBack[] = []): RuleOutcome => ({
  rule: {
    id: 'nova',
    text: 'GINASIO INVENTADO',
    direction: 'out',
    category_id: 'Lazer e cultura',
    category_name: 'Lazer e cultura',
    origin: 'own',
    sequence: 60,
    decided_count: changed_count,
  },
  changed_count,
  held_back,
});

const message = (changed_count: number, held_back?: HeldBack[]) => ({
  outcome: outcomeOf(changed_count, held_back),
  corrected: {
    description: 'COMPRA 4821 GINASIO INVENTADO',
    category_name: 'Lazer e cultura',
    category_kind: 'spending' as const,
  },
  uncategorizedName: UNCATEGORIZED,
  onUndone: nothing,
  onGiveBack: async () => {},
  onGone: nothing,
  onClose: nothing,
});

export const CorrectedSample = () => (
  <Screen
    items={corrected}
    saving={{ [corrected.find(({ source }) => source === 'default')!.id]: 'Educação' }}
    notice={<RuleCreatedMessage {...message(12)} />}
  />
);
export const NothingYetSample = () => (
  <Screen
    items={corrected}
    notice={<RuleCreatedMessage {...message(0)} />}
  />
);
/** She has corrected another one since. */
export const EarlierRuleSample = () => (
  <Screen items={corrected} notice={<RuleCreatedMessage {...message(12)} earlier />} />
);
/** The real screen has it after "Anular regra": here the button is pressed by whoever looks. */
export const UndoSample = () => {
  useState(() => answerWith({ rules: [outcomeOf(12).rule] }));
  return <Screen items={corrected} notice={<RuleCreatedMessage {...message(12)} />} />;
};
export const NotSavedSample = () => (
  <Screen
    items={corrected}
    notice={
      <Message kind="danger" onClose={nothing}>
        <p>{copy.category.notSaved}</p>
      </Message>
    }
  />
);
export const HeldBackSample = () => (
  <Screen
    items={corrected}
    notice={<RuleCreatedMessage {...message(3, HELD)} />}
  />
);
export const FilteredSample = () => <Screen items={movements(3, 1)} only={UNCATEGORIZED} />;
export const AllCategorizedSample = () => (
  <Screen items={movements(1, 1).filter(({ category_kind }) => category_kind !== 'uncategorized')} only={UNCATEGORIZED} />
);

const EXAMPLES: RulePreview['examples'] = [
  { description: 'COMPRA 4821 GINASIO INVENTADO', count: 4 },
  { description: 'COMPRA 1234 GINASIO INVENTADO MATOSINHOS', count: 2 },
  { description: 'DD GINASIO INVENTADO MENSALIDADE', count: 1 },
  { description: 'PAG 9876 GINASIO INVENTADO LOJA', count: 1 },
  { description: 'REEMBOLSO GINASIO INVENTADO', count: 1 },
];
const proposal = (text: string, preview: RulePreview, description = `COMPRA 4821 ${text}`) => (
  <RuleDialog
    description={description}
    proposal={{ text, direction: 'out', preview }}
    category={{ id: 'Lazer e cultura', name: 'Lazer e cultura' }}
    onDeclined={nothing}
    onCreated={nothing}
  />
);
const Proposed = ({ children }: { children: ReactNode }) => (
  <Screen items={movements(3, 1)} only={UNCATEGORIZED}>
    {children}
  </Screen>
);
export const RuleSample = () => <Proposed>{proposal('GINASIO INVENTADO', previewOf(11, [], EXAMPLES))}</Proposed>;
export const RuleHeldBackSample = () => <Proposed>{proposal('GINASIO INVENTADO', previewOf(3, HELD, EXAMPLES.slice(2)))}</Proposed>;
export const RuleAloneSample = () => <Proposed>{proposal('GINASIO INVENTADO', previewOf(0))}</Proposed>;
export const RuleShortSample = () => <Proposed>{proposal('12', previewOf(0), '12')}</Proposed>;
export const RuleLongSample = () => (
  <Proposed>
    {proposal(
      LONG.slice(0, 100),
      previewOf(
        1036,
        [held(LONG.slice(0, 100), 'Transferência entre contas próprias', 1)],
        [LONG, `${LONG}K`, `${LONG}L`].map((description, index) => ({ description, count: 340 - index })),
      ),
      LONG,
    )}
  </Proposed>
);
