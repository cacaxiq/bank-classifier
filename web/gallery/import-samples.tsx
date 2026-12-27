// The steps of the import with invented data and nothing behind them.
import { useEffect, type ReactNode } from 'react';
import {
  tellImportFailed,
  type Account,
  type ImportPreview,
  type ImportResult,
  type InterpretedRow,
  type RejectedRow,
} from '../src/api/client';
import { Page } from '../src/components/Page';
import { Shell } from '../src/components/Shell';
import { messages } from '../src/messages';
import { ColumnsStep } from '../src/screens/import/ColumnsStep';
import { FileStep } from '../src/screens/import/FileStep';
import { RememberedStep } from '../src/screens/import/RememberedStep';
import { ResultStep } from '../src/screens/import/ResultStep';

const nothing = () => {};
const ACCOUNTS: Account[] = [
  { id: '1', name: 'Conta à ordem CGD', type: 'checking', has_mapping: false, transaction_count: 0 },
  { id: '2', name: 'Conta da casa', type: 'checking', has_mapping: false, transaction_count: 0 },
];
const STATEMENT = { accountId: '1', file: new File(['x'], 'extrato.csv') };

const LONG =
  'TRF DE UMA DESCRICAO MUITO COMPRIDA QUE UM BANCO PODE ESCREVER SEM ESPACOS_NEM_QUEBRAS_' +
  'ABCDEFGHIJ'.repeat(12) +
  ' E QUE CONTINUA ATE AO FIM';

const day = (number: number) => String(number).padStart(2, '0');
const MOVEMENTS: [number, string, number, number][] = [
  [28, 'COMPRA 4821 GINASIO  INVENTADO', -2990, 120433],
  [27, 'TRF ORDENADO EMPRESA X', 150000, 123423],
  [26, 'FARMÁCIA SÃO JOÃO INVENTADA', -1245, -26577],
  [25, LONG, -103875, -25332],
  [24, 'DD ELETRICIDADE INVENTADA', -6184, 78543],
  [23, 'CAFE CENTRAL DE LADO NENHUM', -120, 84727],
  [22, 'REEMBOLSO LOJA INVENTADA', 2000, 84847],
];
const point = (cents: number) => (cents / 100).toFixed(2);

const PREVIEW: ImportPreview = {
  file_kind: 'csv',
  header_row: 13,
  header_candidates: [
    { row_number: 7, cells: ['Resumo', 'Entradas', 'Saídas', 'Período de ••-••-•••• a ••-••-••••'] },
    { row_number: 9, cells: ['Titular', 'NOME INVENTADO QUE É BASTANTE COMPRIDO PARA OCUPAR DUAS LINHAS', 'EUR'] },
    { row_number: 13, cells: ['Data lançamento', 'Data valor', 'Descrição', 'Montante', 'Tipo', 'Saldo'] },
    ...Array.from({ length: 6 }, (_, index) => ({
      row_number: 30 + index,
      cells: ['Subtotal', `LOJA INVENTADA ${'ABCDEFGHIJ'.repeat(index)}`, 'Total'],
    })),
  ],
  readable_row_count: 42,
  columns: ['Data lançamento', 'Data valor', 'Descrição', 'Montante', 'Tipo', 'Saldo'],
  sample_rows: [
    ...MOVEMENTS.map(([date, text, amount, balance]) => [
      `${day(date)}-03-2026`,
      `${day(date)}-03-2026`,
      text,
      point(amount),
      amount < 0 ? 'Débito' : 'Crédito',
      point(balance),
    ]),
    ['Saldo final', '', '', '', '', '828.47'],
  ],
  ignored_line_count: 11,
  layout_changed: false,
  sign_undecided: false,
  proposed_mapping: {
    header_row: 13,
    date_column: 'Data lançamento',
    description_column: 'Descrição',
    amount_mode: 'signed',
    amount_column: 'Montante',
    positive_is_spending: false,
  },
  interpreted_rows: [
    ...MOVEMENTS.map(
      ([date, text, amount], index): InterpretedRow => ({
        row_number: 14 + index,
        movement_date: `2026-03-${day(date)}`,
        description: text.replace('  ', ' '),
        amount_cents: amount,
        direction: amount < 0 ? 'out' : 'in',
      }),
    ),
    { row_number: 21, reject_reason: 'date_unreadable' },
  ],
};

const Frame = ({ children }: { children: ReactNode }) => (
  <Shell>
    <Page heading={messages.import.title}>{children}</Page>
  </Shell>
);
const File1 = ({ done = false }) => (
  <FileStep accounts={ACCOUNTS} done={done} disabled={false} onChange={nothing} onRead={nothing} />
);

export const ImportFileSample = () => (
  <Frame>
    <File1 />
  </Frame>
);

export const ImportColumnsSample = () => (
  <Frame>
    <File1 done />
    <ColumnsStep statement={STATEMENT} account={ACCOUNTS[0]!} preview={PREVIEW} onImporting={nothing} onImported={nothing} />
  </Frame>
);

export const ImportUnknownSample = () => (
  <Frame>
    <File1 done />
    <ColumnsStep
      statement={STATEMENT}
      account={ACCOUNTS[0]!}
      preview={{
        ...PREVIEW,
        header_row: 1,
        ignored_line_count: 0,
        columns: ['Quando', 'Quando (2)', 'O quê', 'Quanto', 'Coluna 5', 'Resto'],
        proposed_mapping: undefined,
        interpreted_rows: undefined,
      }}
      onImporting={nothing}
      onImported={nothing}
    />
  </Frame>
);

const TWO_COLUMNS: ImportPreview = {
  ...PREVIEW,
  file_kind: 'xlsx',
  columns: ['Data', 'Descrição', 'Débito', 'Crédito', 'Saldo'],
  sample_rows: MOVEMENTS.map(([date, text, amount, balance]) => [
    `2026-03-${day(date)}`,
    text,
    amount < 0 ? point(-amount) : '',
    amount < 0 ? '' : point(amount),
    point(balance),
  ]),
  proposed_mapping: {
    header_row: 13,
    date_column: 'Data',
    description_column: 'Descrição',
    amount_mode: 'debit_credit',
    debit_column: 'Débito',
    credit_column: 'Crédito',
    positive_is_spending: false,
  },
  interpreted_rows: [
    ...PREVIEW.interpreted_rows!.slice(0, -1),
    { row_number: 21, reject_reason: 'debit_and_credit_both_filled' },
  ],
};
export const ImportTwoColumnsSample = () => <Columns preview={TWO_COLUMNS} />;
export const ImportTwoColumnsSwappedSample = () => <Columns preview={{ ...TWO_COLUMNS, mostly_money_in: true }} />;
export const ImportTwoColumnsRememberedSample = () => (
  <ImportRememberedSample preview={{ ...remembered(TWO_COLUMNS, TWO_COLUMNS.proposed_mapping), mostly_money_in: true }} />
);
/** One month in each sheet, and rows with a problem after those shown. */
export const ImportLeftOutSample = () => (
  <Columns
    preview={{
      ...PREVIEW,
      file_kind: 'xlsx',
      sheet: { name: `Março ${'ABCDEFGHIJ'.repeat(8)}`, unread_count: 11 },
      rejected_row_count: 130,
      rejected_rows: Array.from({ length: 100 }, (_, index) => ({
        row_number: 30 + index,
        reason: 'date_unreadable',
        cells: ['16-3-2026', '16-3-2026', index === 1 ? LONG : 'LOJA INVENTADA', '-1.00'],
      })),
    }}
  />
);
const UNREADABLE: ImportPreview = {
  ...PREVIEW,
  readable_row_count: 0,
  interpreted_rows: PREVIEW.interpreted_rows!.map(({ row_number }) => ({ row_number, reject_reason: 'date_unreadable' })),
};
export const ImportNothingReadableSample = () => <Columns preview={UNREADABLE} />;
export const ImportNothingReadableRememberedSample = () => <ImportRememberedSample preview={remembered(UNREADABLE)} />;

export const ImportMoneyInSample = () => (
  <Frame>
    <File1 done />
    <ColumnsStep
      statement={STATEMENT}
      account={ACCOUNTS[0]!}
      preview={{
        ...PREVIEW,
        interpreted_rows: PREVIEW.interpreted_rows!.map((row) =>
          row.amount_cents === undefined ? row : { ...row, amount_cents: Math.abs(row.amount_cents), direction: 'in' },
        ),
        mostly_money_in: true,
      }}
      onImporting={nothing}
      onImported={nothing}
    />
  </Frame>
);

const CHECKING = PREVIEW.proposed_mapping!;
const remembered = (preview: ImportPreview, mapping = CHECKING): ImportPreview => ({
  ...preview,
  proposed_mapping: undefined,
  remembered_mapping: mapping,
});
export const ImportRememberedSample = ({ preview = remembered(PREVIEW) }) => (
  <Frame>
    <File1 done />
    <RememberedStep
      statement={STATEMENT}
      account={ACCOUNTS[0]!}
      preview={preview}
      mapping={preview.remembered_mapping!}
      onRemap={nothing}
      onImporting={nothing}
      onImported={nothing}
    />
  </Frame>
);
const Columns = ({ preview, account = ACCOUNTS[0]! }: { preview: ImportPreview; account?: Pick<Account, 'name' | 'type'> }) => (
  <Frame>
    <File1 done />
    <ColumnsStep statement={STATEMENT} account={account} preview={preview} onImporting={nothing} onImported={nothing} />
  </Frame>
);
export const ImportLayoutChangedSample = () => (
  <Columns
    preview={{
      ...PREVIEW,
      layout_changed: true,
      remembered_mapping: { ...CHECKING, date_column: 'Data', amount_column: 'Valor' },
    }}
  />
);
/** She does it again, with the other date chosen. */
export const ImportOtherDateSample = () => (
  <Columns preview={{ ...PREVIEW, remembered_mapping: { ...CHECKING, date_column: 'Data valor' } }} />
);

const CARD_ROWS: [number, string, number][] = [
  [28, 'COMPRA 0000 LIVRARIA INVENTADA', 3450],
  [23, 'RESTAURANTE DE LADO NENHUM', 4210],
  [21, 'SUPERMERCADO INVENTADO MATOSINHOS', 7725],
  [19, 'POSTO DE COMBUSTIVEL INVENTADO', 5500],
  [16, 'CINEMA INVENTADO', 1430],
  [12, 'PAGAMENTO CARTAO DE CREDITO', -30000],
  [8, 'STREAMING INVENTADO', 1099],
];
const CARD_MAPPING = { ...CHECKING, header_row: 11, date_column: 'Data de lançamento', positive_is_spending: true };
const cardPreview = (positiveIsSpending: boolean): ImportPreview => ({
  ...PREVIEW,
  header_row: 11,
  columns: ['Data de lançamento', 'Data valor', 'Descrição', 'Rede', 'Montante'],
  sample_rows: CARD_ROWS.map(([date, text, cents]) => [
    `${day(date)}-03-2026`,
    `${day(date)}-03-2026`,
    text,
    cents < 0 ? '-' : 'Visa',
    point(cents),
  ]),
  proposed_mapping: { ...CARD_MAPPING, positive_is_spending: positiveIsSpending },
  mostly_money_in: !positiveIsSpending,
  interpreted_rows: CARD_ROWS.map(([date, description, cents], index) => ({
    row_number: 12 + index,
    movement_date: `2026-03-${day(date)}`,
    description,
    amount_cents: positiveIsSpending ? -cents : cents,
    direction: positiveIsSpending === cents > 0 ? 'out' : 'in',
  })),
});
export const ImportCardSample = () => <Columns preview={cardPreview(true)} />;
export const ImportCardWrongSample = () => <Columns preview={cardPreview(false)} />;
export const ImportCardRememberedSample = () => (
  <ImportRememberedSample preview={remembered(cardPreview(true), CARD_MAPPING)} />
);
const FOUND = {
  account_id: '2',
  account_name: ACCOUNTS[1]!.name,
  row_count: 42,
  file_row_count: 45,
  confirmation_required: true,
  import_id: '1',
  import_file_name: 'movimentos_março.csv',
  import_row_count: 42,
  import_count: 1,
  imported_at: '2026-04-02T10:00:00Z',
};
/** Only the warning; the rest comes when the box is ticked. */
export const ImportOtherAccountSample = () => (
  <Columns
    preview={{
      ...PREVIEW,
      layout_changed: true,
      remembered_mapping: CARD_MAPPING,
      found_in_other_account: FOUND,
      mapping_not_remembered: 'column_name_repeated',
    }}
    account={{ name: 'Cartão CGD', type: 'credit_card' }}
  />
);
export const ImportOtherAccountRememberedSample = () => (
  <ImportRememberedSample
    preview={{
      ...remembered(cardPreview(false), CARD_MAPPING),
      found_in_other_account: {
        ...FOUND,
        account_name: LONG,
        import_file_name: `movimentos_${'ABCDEFGHIJ'.repeat(6)}_março.csv`,
        import_row_count: 30,
        import_count: 12,
      },
    }}
  />
);
/** A few rows only: told, and nothing to confirm. */
export const ImportSomeInOtherAccountSample = () => (
  <Columns
    preview={{ ...PREVIEW, found_in_other_account: { ...FOUND, row_count: 6, import_row_count: 6, confirmation_required: false } }}
  />
);
export const ImportSignSample = () => (
  <Columns
    preview={{
      ...cardPreview(true),
      proposed_mapping: { ...CARD_MAPPING, positive_is_spending: undefined },
      interpreted_rows: undefined,
      mostly_money_in: undefined,
      sign_undecided: true,
    }}
  />
);
export const ImportLikeCheckingSample = () => (
  <Columns
    preview={{ ...PREVIEW, layout_changed: true, remembered_mapping: CARD_MAPPING }}
    account={{ name: 'Cartão CGD', type: 'credit_card' }}
  />
);
export function ImportFailedElsewhereSample({ children }: { children: ReactNode }) {
  useEffect(() => tellImportFailed(`movimentos_${'ABCDEFGHIJ'.repeat(5)}_março.csv`), []);
  return children;
}

const result = (added: number, skipped: number, fileName: string, rejected: RejectedRow[]): ImportResult => ({
  import: {
    id: '1',
    account_id: '1',
    account_name: ACCOUNTS[0]!.name,
    file_name: fileName,
    imported_at: '2026-04-02T10:00:00Z',
    added_count: added,
    skipped_count: skipped,
    rejected_count: rejected.length,
    transaction_count: added,
  },
  mapping_used: PREVIEW.proposed_mapping!,
  rejected_rows: rejected,
});

export const ImportResultSample = () => (
  <Frame>
    <ResultStep
      onAgain={nothing}
      result={result(1036, 17, `movimentos_${'ABCDEFGHIJ'.repeat(6)}_março.csv`, [
        { row_number: 214, reason: 'amount_unreadable', cells: ['05-03-2026', '05-03-2026', LONG, 'a confirmar', '', ''] },
        { row_number: 388, reason: 'description_missing', cells: ['06-03-2026', '06-03-2026', '', '-12.00', 'Débito', '1.00'] },
        { row_number: 1049, reason: 'date_unreadable', cells: ['Saldo final', '', '', '', '', '828.47'] },
      ])}
    />
  </Frame>
);

export const ImportNothingNewSample = () => (
  <Frame>
    <ResultStep onAgain={nothing} result={result(0, 42, 'extrato-março.csv', [])} />
  </Frame>
);
