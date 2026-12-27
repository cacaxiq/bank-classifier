// The steps of the import with invented data and nothing behind them.
import type { ReactNode } from 'react';
import type { Account, ImportPreview, ImportResult, InterpretedRow, RejectedRow } from '../src/api/client';
import { Page } from '../src/components/Page';
import { Shell } from '../src/components/Shell';
import { messages } from '../src/messages';
import { ColumnsStep } from '../src/screens/import/ColumnsStep';
import { FileStep } from '../src/screens/import/FileStep';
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
    <ColumnsStep statement={STATEMENT} preview={PREVIEW} onImporting={nothing} onImported={nothing} />
  </Frame>
);

export const ImportUnknownSample = () => (
  <Frame>
    <File1 done />
    <ColumnsStep
      statement={STATEMENT}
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

export const ImportMoneyInSample = () => (
  <Frame>
    <File1 done />
    <ColumnsStep
      statement={STATEMENT}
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
