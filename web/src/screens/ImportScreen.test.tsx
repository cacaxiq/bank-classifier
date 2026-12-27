import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import type { Account, ColumnMapping, ImportPreview, ImportResult } from '../api/client';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { ImportScreen } from './ImportScreen';

const { file: fileCopy, columns: copy, result: resultCopy, problems } = messages.import;

/** Stands for the API, faithful to contracts/openapi.yaml. */
type Sent = {
  account: unknown;
  name: string;
  text: string;
  mapping: ColumnMapping | undefined;
  /** Another line chosen as the header. */
  headerRow?: string;
  /** The part as it was sent; undefined when it was not. */
  moneyIn: string | undefined;
  otherAccount: string | undefined;
};
type Answer = Response | Promise<Response>;
const answers = {
  accounts: vi.fn<() => Answer>(),
  preview: vi.fn<(sent: Sent) => Answer>(),
  store: vi.fn<(sent: Sent) => Answer>(),
};

const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const problem = (status: number, code: string) =>
  json(status, { type: 'about:blank', title: '', status, code });
const account = (name: string): Account => ({
  id: name,
  name,
  type: 'checking',
  has_mapping: false,
  transaction_count: 0,
});
const mapping = (date: string, description: string, amount: string): ColumnMapping => ({
  header_row: 13,
  date_column: date,
  description_column: description,
  amount_mode: 'signed',
  amount_column: amount,
  positive_is_spending: false,
});
const PROPOSED = mapping('Data lançamento', 'Descrição', 'Montante');
const CANDIDATES = [
  { row_number: 9, cells: ['Período', '••-••-••••', 'EUR', ''] },
  { row_number: 13, cells: ['Data lançamento', 'Data valor', 'Descrição', 'Montante', 'Saldo'] },
];
const PREVIEW: ImportPreview = {
  file_kind: 'csv',
  header_row: 13,
  header_candidates: CANDIDATES,
  readable_row_count: 42,
  columns: ['Data lançamento', 'Data valor', 'Descrição', 'Montante', 'Saldo'],
  sample_rows: [
    ['05-03-2026', '06-03-2026', 'FARMÁCIA  SÃO JOÃO', '-1234.56', '10.00'],
    ['Saldo final', '', '', '', '10.00', 'a mais'],
  ],
  ignored_line_count: 11,
  layout_changed: false,
  sign_undecided: false,
  mostly_money_in: false,
  proposed_mapping: PROPOSED,
  interpreted_rows: [
    {
      row_number: 14,
      movement_date: '2026-03-05',
      description: 'FARMÁCIA SÃO JOÃO',
      amount_cents: -123456,
      direction: 'out',
    },
    { row_number: 15, reject_reason: 'date_unreadable' },
  ],
};
const readAs = (description: string): ImportPreview => ({
  ...PREVIEW,
  interpreted_rows: [{ ...PREVIEW.interpreted_rows![0]!, description }],
});
const stored = (added: number, rejected: ImportResult['rejected_rows'] = [], skipped = 0): ImportResult => ({
  import: {
    id: '1',
    account_id: 'Conta',
    account_name: 'Conta à ordem',
    file_name: 'extrato.csv',
    imported_at: '2026-04-02T10:00:00Z',
    added_count: added,
    skipped_count: skipped,
    rejected_count: rejected.length,
    transaction_count: added,
  },
  mapping_used: PROPOSED,
  rejected_rows: rejected,
});

/** An answer that arrives when the test says so. */
function held() {
  let arrive!: (answer: Response) => void;
  const answer = new Promise<Response>((resolve) => (arrive = resolve));
  return { answer, arrive };
}

beforeEach(() => {
  answers.accounts.mockReset().mockImplementation(() => json(200, [account('Conta')]));
  answers.preview.mockReset().mockImplementation(() => json(200, PREVIEW));
  answers.store.mockReset().mockImplementation(() => json(201, stored(42)));
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    if (address === '/api/session') return new Response(null, { status: 204 });
    if (address === '/api/accounts') return answers.accounts();
    expect(['/api/imports', '/api/imports/preview']).toContain(address);
    // The browser writes the content type, with the boundary.
    expect(options.headers).not.toHaveProperty('Content-Type');
    const body = options.body as FormData;
    const file = body.get('file') as File;
    const sentMapping = body.get('mapping');
    const sent = {
      account: body.get('account_id'),
      name: file.name,
      text: await file.text(),
      mapping: sentMapping === null ? undefined : JSON.parse(String(sentMapping)),
      ...(body.has('header_row') ? { headerRow: String(body.get('header_row')) } : {}),
      moneyIn: body.has('money_in_confirmed') ? String(body.get('money_in_confirmed')) : undefined,
      otherAccount: body.has('other_account_confirmed') ? String(body.get('other_account_confirmed')) : undefined,
    };
    return address === '/api/imports' ? answers.store(sent) : answers.preview(sent);
  });
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function open(address = '/importar') {
  render(
    <MemoryRouter initialEntries={[address]}>
      <Shell>
        <Routes>
          <Route path="/" element={<p>início</p>} />
          <Route path="/importar" element={<ImportScreen />} />
        </Routes>
      </Shell>
    </MemoryRouter>,
  );
}
const FILE = new File(['conteúdo'], 'extrato.csv');
const fileField = () => screen.findByLabelText<HTMLInputElement>(fileCopy.field);
const button = (name: string) => screen.getByRole<HTMLButtonElement>('button', { name });
const select = (name: string) => screen.getByRole<HTMLSelectElement>('combobox', { name });
const stepHeading = (name: string) => screen.findByRole('heading', { level: 2, name });
const tableRows = (name: string) =>
  within(screen.getByRole('table', { name }))
    .getAllByRole('row')
    .slice(1)
    .map((row) => [...row.children].map(({ textContent }) => textContent));

async function readFile(file = FILE) {
  open();
  await userEvent.upload(await fileField(), file);
  await userEvent.click(button(fileCopy.submit));
}
async function openColumns(file = FILE) {
  await readFile(file);
  await stepHeading(copy.heading);
}

test('S-001/AC-13: recognised columns are chosen, the reading is shown, and she imports at once', async () => {
  await openColumns();
  expect(answers.preview).toHaveBeenCalledExactlyOnceWith({
    account: 'Conta',
    name: 'extrato.csv',
    text: 'conteúdo',
    mapping: undefined,
    moneyIn: undefined,
  });
  expect(document.activeElement).toBe(await stepHeading(copy.heading));
  expect(screen.getByText(copy.recognised)).toBeDefined();
  expect(select(copy.date).value).toBe('Data lançamento');
  expect(select(copy.description).value).toBe('Descrição');
  expect(select(copy.amount).value).toBe('Montante');
  expect(
    screen.getByText(
      'A tabela começa na linha 13. 11 linhas fora da tabela (dados da conta e rodapé) foram ignoradas e não são guardadas.',
    ),
  ).toBeDefined();
  expect(tableRows(copy.reading)).toEqual([
    ['05/03/2026', 'FARMÁCIA SÃO JOÃO', 'Saída -1\u00a0234,56\u00a0€'],
    ['Data ilegível: a linha 15 não vai ser importada.'],
  ]);

  await userEvent.click(button(copy.submit));
  expect(document.activeElement).toBe(await stepHeading(resultCopy.heading));
  expect(answers.store).toHaveBeenCalledExactlyOnceWith({
    account: 'Conta',
    name: 'extrato.csv',
    text: 'conteúdo',
    mapping: PROPOSED,
    moneyIn: undefined,
  });
  expect(screen.getByText('42 movimentos importados.')).toBeDefined();
  expect(screen.queryByRole('table')).toBeNull();
  expect(screen.queryByLabelText(fileCopy.field)).toBeNull();
  expect(screen.getByRole('link', { name: 'Ver movimentos' }).getAttribute('href')).toBe('/movimentos');
});

test('the raw table is the file as it is, isolated, with the columns in use marked', async () => {
  await openColumns();
  const table = within(screen.getByRole('table', { name: copy.raw }));
  expect(table.getAllByRole('columnheader').map(({ textContent }) => textContent)).toEqual([
    'Data Data lançamento',
    'Data valor',
    'Descrição Descrição',
    'Montante Montante',
    'Saldo',
    // The file has a row with one cell more than the header.
    copy.unnamed,
  ]);
  expect(tableRows(copy.raw)[1]).toEqual(['Saldo final', '', '', '', '10.00', 'a mais']);
  expect(table.getByText('Data valor').tagName).toBe('BDI');
  expect(table.getAllByRole('cell').every((cell) => cell.firstElementChild?.tagName === 'BDI')).toBe(true);
});

test('S-001/AC-2: without a proposal she chooses the three columns, and only then can import', async () => {
  answers.preview.mockImplementationOnce(() =>
    json(200, { ...PREVIEW, ignored_line_count: 0, proposed_mapping: undefined, interpreted_rows: undefined }),
  );
  await openColumns();
  expect(screen.getByText(copy.unknown)).toBeDefined();
  expect(screen.queryByText(/fora da tabela/)).toBeNull();
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  await userEvent.selectOptions(select(copy.description), 'Descrição');
  expect(screen.queryByRole('table', { name: copy.reading })).toBeNull();
  expect(button(copy.submit).disabled).toBe(true);
  expect(answers.preview).toHaveBeenCalledTimes(1);

  await userEvent.selectOptions(select(copy.amount), 'Montante');
  await screen.findByRole('table', { name: copy.reading });
  const chosen = mapping('Data valor', 'Descrição', 'Montante');
  // The sign is not hers to know: the application reads it in the file.
  expect(answers.preview.mock.lastCall?.[0].mapping).toEqual({ ...chosen, positive_is_spending: undefined });
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(answers.store.mock.lastCall?.[0].mapping).toEqual(chosen);
});

test('a choice changed asks again, and an answer to an earlier choice is dropped', async () => {
  await openColumns();
  const slow = held();
  const last = held();
  answers.preview.mockReturnValueOnce(slow.answer).mockReturnValueOnce(last.answer);
  await userEvent.selectOptions(select(copy.description), 'Data valor');
  // The old reading stays, marked as about to change, and cannot be imported.
  expect(screen.getByRole('table', { name: new RegExp(copy.reading) }).getAttribute('aria-busy')).toBe('true');
  expect(button(copy.submit).disabled).toBe(true);
  await userEvent.selectOptions(select(copy.description), 'Saldo');
  expect(answers.preview).toHaveBeenCalledTimes(3);

  last.arrive(json(200, readAs('a última')));
  await screen.findByText('a última');
  slow.arrive(json(200, readAs('a anterior')));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(screen.queryByText('a anterior')).toBeNull();
  expect(button(copy.submit).disabled).toBe(false);
});

test('a column chosen twice is refused beside the select, without a request', async () => {
  await openColumns();
  await userEvent.selectOptions(select(copy.date), 'Montante');
  expect(screen.getByRole('alert').textContent).toBe('Escolha três colunas diferentes.');
  expect(select(copy.date).getAttribute('aria-invalid')).toBe('true');
  expect(select(copy.amount).getAttribute('aria-invalid')).toBeNull();
  expect(screen.getByRole('columnheader', { name: 'Data + Montante Montante' })).toBeDefined();
  expect(button(copy.submit).disabled).toBe(true);
  expect(answers.preview).toHaveBeenCalledTimes(1);
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  await screen.findByRole('table', { name: copy.reading });
  expect(screen.queryByRole('alert')).toBeNull();
});

test('a reading that fails says so and can be asked for again', async () => {
  await openColumns();
  answers.preview.mockImplementationOnce(() => problem(500, 'unexpected_error'));
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  expect((await screen.findByRole('alert')).textContent).toContain(messages.errors.unexpected);
  expect(button(copy.submit).disabled).toBe(true);
  await userEvent.click(button(messages.errors.retry));
  await screen.findByRole('table', { name: copy.reading });
  expect(select(copy.date).value).toBe('Data valor');
  expect(button(copy.submit).disabled).toBe(false);
});

test('while it imports a second press sends nothing and nothing can be changed', async () => {
  await openColumns();
  const slow = held();
  answers.store.mockReturnValueOnce(slow.answer);
  await userEvent.click(button(copy.submit));
  await userEvent.click(button(copy.submitting));
  expect(answers.store).toHaveBeenCalledTimes(1);
  expect(select(copy.date).disabled).toBe(true);
  expect((await fileField()).disabled).toBe(true);
  slow.arrive(json(201, stored(1)));
  await screen.findByText('1 movimento importado.');
});

test.each([
  [422, 'no_readable_rows', problems.no_readable_rows],
  [422, 'mapping_invalid', problems.mapping_invalid],
  [422, 'debit_credit_columns', problems.debit_credit_columns],
  [413, 'file_too_large', problems.file_too_large],
  [422, 'file_not_readable', problems.file_not_readable],
  [404, 'not_found', problems.account_gone],
  [500, 'unexpected_error', messages.errors.unexpected],
])('an import refused with %i %s says why and keeps what she chose', async (status, code, text) => {
  await openColumns();
  answers.store.mockImplementationOnce(() => problem(status, code));
  await userEvent.click(button(copy.submit));
  expect((await screen.findByRole('alert')).textContent).toContain(text);
  expect(select(copy.amount).value).toBe('Montante');
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
});

test.each([
  [413, 'file_too_large', problems.file_too_large],
  [422, 'file_type_not_accepted', `${problems.file_not_readable} ${problems.openedByExcel}`],
  [422, 'header_missing', problems.header_missing],
  [422, 'file_not_readable', problems.file_not_readable],
])('S-001/AC-8: a file refused with %i %s: the error is of the field', async (status, code, text) => {
  answers.preview.mockImplementationOnce(() => problem(status, code));
  open();
  const input = await fileField();
  await userEvent.upload(input, FILE);
  await userEvent.click(button(fileCopy.submit));
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toBe(text);
  expect(input.getAttribute('aria-describedby')?.split(' ')).toContain(alert.id);
  expect(input.getAttribute('aria-invalid')).toBe('true');
  expect(document.activeElement).toBe(input);
  expect(screen.getByText('extrato.csv')).toBeDefined();
  expect(screen.queryByRole('heading', { name: copy.heading })).toBeNull();
  await userEvent.click(button(fileCopy.submit));
  await stepHeading(copy.heading);
  expect(screen.queryByRole('alert')).toBeNull();
});

test('a failure that is not of the file is told beside the step', async () => {
  answers.preview.mockImplementationOnce(() => problem(500, 'unexpected_error'));
  open();
  const input = await fileField();
  await userEvent.upload(input, FILE);
  await userEvent.click(button(fileCopy.submit));
  expect((await screen.findByRole('alert')).textContent).toContain(messages.errors.unexpected);
  expect(input.getAttribute('aria-invalid')).toBeNull();
});

test('SP-003/TC-6: a file over 10 MB is refused when chosen and never sent; one of 10 MB is sent', async () => {
  open();
  const input = await fileField();
  await userEvent.upload(input, new File([new Uint8Array(10 * 1024 * 1024 + 1)], 'grande.csv'));
  expect(screen.getByRole('alert').textContent).toBe(problems.file_too_large);
  await userEvent.click(button(fileCopy.submit));
  expect(screen.getByRole('alert').textContent).toBe(problems.file_too_large);
  expect(document.activeElement).toBe(input);
  expect(answers.preview).not.toHaveBeenCalled();

  await userEvent.upload(input, new File([new Uint8Array(10 * 1024 * 1024)], 'limite.csv'));
  expect(screen.queryByRole('alert')).toBeNull();
  await userEvent.click(button(fileCopy.submit));
  await stepHeading(copy.heading);
});

test('nothing chosen: each field says what is missing, and the first has the focus', async () => {
  answers.accounts.mockImplementation(() => json(200, [account('Casa'), account('Conta')]));
  open();
  const input = await fileField();
  await userEvent.click(button(fileCopy.submit));
  expect(screen.getAllByRole('alert').map(({ textContent }) => textContent)).toEqual([
    fileCopy.accountMissing,
    'Escolha um ficheiro.',
  ]);
  expect(document.activeElement).toBe(select(fileCopy.account));
  await userEvent.selectOptions(select(fileCopy.account), 'Casa');
  await userEvent.click(button(fileCopy.submit));
  expect(document.activeElement).toBe(input);
  await userEvent.upload(input, FILE);
  await userEvent.click(button(fileCopy.submit));
  await stepHeading(copy.heading);
  expect(answers.preview.mock.lastCall?.[0].account).toBe('Casa');
});

test('a file that changed on the disk has to be chosen again', async () => {
  open();
  const input = await fileField();
  const gone = new File(['x'], 'extrato.csv');
  gone.arrayBuffer = () => Promise.reject(new DOMException('', 'NotReadableError'));
  await userEvent.upload(input, gone);
  await userEvent.click(button(fileCopy.submit));
  expect((await screen.findByRole('alert')).textContent).toBe(fileCopy.changed);
  expect(input.files).toHaveLength(0);
  expect(screen.getByText(messages.file.none)).toBeDefined();
  expect(answers.preview).not.toHaveBeenCalled();
});

test('another account or file takes the next step away, also while the file is being read', async () => {
  answers.accounts.mockImplementation(() => json(200, [account('Casa'), account('Conta')]));
  open();
  const input = await fileField();
  await userEvent.selectOptions(select(fileCopy.account), 'Casa');
  await userEvent.upload(input, FILE);
  await userEvent.click(button(fileCopy.submit));
  await stepHeading(copy.heading);
  await userEvent.selectOptions(select(fileCopy.account), 'Conta');
  expect(screen.queryByRole('heading', { name: copy.heading })).toBeNull();

  const slow = held();
  answers.preview.mockReturnValueOnce(slow.answer);
  await userEvent.click(button(fileCopy.submit));
  await waitFor(() => expect(answers.preview).toHaveBeenCalledTimes(2));
  button(fileCopy.submitting);
  await userEvent.upload(input, new File(['outro'], 'outro.csv'));
  slow.arrive(json(200, PREVIEW));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(screen.queryByRole('heading', { name: copy.heading })).toBeNull();
  button(fileCopy.submit);
});

test('S-001/AC-7: the rows left out, with their line, reason and content', async () => {
  answers.store.mockImplementationOnce(() =>
    json(
      201,
      stored(1, [{ row_number: 15, reason: 'amount_unreadable', cells: ['05-03-2026', '', 'CAFÉ', 'n/d'] }]),
    ),
  );
  await openColumns();
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(tableRows('1 linha não foi importada:')).toEqual([
    ['15', 'Montante ilegível', '05-03-2026 · CAFÉ · n/d'],
  ]);

  await userEvent.click(button(resultCopy.again));
  expect(screen.getByText(messages.file.none)).toBeDefined();
  expect(document.activeElement).toBe(screen.getByRole('main'));
  expect(select(fileCopy.account).value).toBe('Conta');
});

test('many rows left out: the first hundred, then all when she asks', async () => {
  const rows = Array.from({ length: 101 }, (_, index) => ({
    row_number: index + 2,
    reason: 'description_missing' as const,
    cells: ['x'],
  }));
  answers.store.mockImplementationOnce(() => json(201, stored(1, rows)));
  await openColumns();
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(tableRows('101 linhas não foram importadas:')).toHaveLength(100);
  // Faster than the simulated pointer on so many rows.
  fireEvent.click(button(resultCopy.showAll));
  expect(tableRows('101 linhas não foram importadas:')).toHaveLength(101);
});

test('SP-004/TC-9: how it will be read comes before the raw table; the result names account and file', async () => {
  await openColumns();
  expect(screen.getAllByRole('table').map((table) => table.querySelector('caption')?.textContent)).toEqual([
    copy.reading,
    copy.raw,
  ]);
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(screen.getByRole('status').textContent).toBe(
    'Concluído:42 movimentos importados.Conta: «Conta à ordem» · Ficheiro: «extrato.csv»',
  );
  // Names that came from outside do not change the order of what is around.
  expect(screen.getByText('«extrato.csv»').tagName).toBe('BDI');
});

test.each([
  [41, 1, 'Concluído:', '41 movimentos importados.', '1 movimento já existia nesta conta e não foi importado outra vez.'],
  [1, 17, 'Concluído:', '1 movimento importado.', '17 movimentos já existiam nesta conta e não foram importados outra vez.'],
  [0, 42, 'Informação:', 'Nenhum movimento novo.', '42 movimentos já existiam nesta conta e não foram importados outra vez.'],
])('S-002/AC-6, AC-11, SP-004/TC-7: %i added and %i already there', async (added, skipped, kind, title, already) => {
  answers.store.mockImplementationOnce(() => json(201, stored(added, [], skipped)));
  await openColumns();
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(screen.getByRole('status').textContent).toBe(
    `${kind}${title}Conta: «Conta à ordem» · Ficheiro: «extrato.csv»${already}`,
  );
});

const MONEY_IN: ImportPreview = { ...PREVIEW, mostly_money_in: true };
const confirmation = () => screen.getByRole<HTMLInputElement>('checkbox', { name: messages.import.moneyIn.confirm });

test('SP-004/TC-4: a file that is mostly money in is imported only after she confirms it', async () => {
  answers.preview.mockImplementation(() => json(200, MONEY_IN));
  await openColumns();
  const warning = screen.getByText(messages.import.moneyIn.title).closest('[role=status]')!;
  expect(warning.textContent).toBe(
    'Atenção:A maioria destes movimentos vai entrar como dinheiro recebido.' +
      'Se for um extrato de cartão de crédito, importe-o numa conta do tipo «Cartão de crédito» com ' +
      '«Neste ficheiro, os valores positivos são despesas» escolhido: sem isso, as compras seriam contadas como receitas.' +
      'Não importe se escolheu só a coluna dos débitos: as despesas seriam contadas como receitas.' +
      'Confirme só se for mesmo dinheiro que entrou nesta conta, como um ordenado. ' +
      'Se se enganar, pode eliminar a importação no Histórico.',
  );
  // Between the reading and the raw table, and read with the checkbox.
  const [reading, raw] = screen.getAllByRole('table');
  expect(reading!.compareDocumentPosition(warning)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  expect(raw!.compareDocumentPosition(warning)).toBe(Node.DOCUMENT_POSITION_PRECEDING);
  expect(document.getElementById(confirmation().getAttribute('aria-describedby')!)?.textContent).toContain(
    messages.import.moneyIn.card.box,
  );
  expect(document.activeElement).toBe(await stepHeading(copy.heading));
  expect(button(copy.submit).disabled).toBe(true);
  expect(screen.getByText(copy.pending.one)).toBeDefined();

  await userEvent.click(confirmation());
  expect(screen.queryByText(copy.pending.one)).toBeNull();
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(answers.store).toHaveBeenCalledTimes(1);
  expect(answers.store.mock.lastCall?.[0].moneyIn).toBe('true');
});

test('SP-004/TC-4: for any other file nothing is asked and nothing is said to the application', async () => {
  await openColumns();
  expect(screen.queryByRole('checkbox', { name: messages.import.moneyIn.confirm })).toBeNull();
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(answers.store.mock.lastCall?.[0].moneyIn).toBeUndefined();
});

test('SP-004 Behavior 10: a change of column clears the confirmation', async () => {
  answers.preview.mockImplementation(() => json(200, MONEY_IN));
  await openColumns();
  await userEvent.click(confirmation());
  expect(button(copy.submit).disabled).toBe(false);
  const slow = held();
  answers.preview.mockReturnValueOnce(slow.answer);
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  // What it would confirm is not known yet.
  expect(confirmation().checked).toBe(false);
  expect(confirmation().disabled).toBe(true);
  slow.arrive(json(200, MONEY_IN));
  await waitFor(() => expect(confirmation().disabled).toBe(false));
  expect(confirmation().checked).toBe(false);
  expect(button(copy.submit).disabled).toBe(true);

  answers.preview.mockImplementationOnce(() => json(200, PREVIEW));
  await userEvent.selectOptions(select(copy.amount), 'Saldo');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  expect(screen.queryByRole('checkbox', { name: messages.import.moneyIn.confirm })).toBeNull();
});

test('SP-004 Behavior 10: a refusal for lack of confirmation shows the same warning', async () => {
  await openColumns();
  answers.store.mockImplementationOnce(() => problem(409, 'money_in_unconfirmed'));
  await userEvent.click(button(copy.submit));
  await screen.findByText(messages.import.moneyIn.title);
  expect(screen.queryByRole('alert')).toBeNull();
  expect(button(copy.submit).disabled).toBe(true);
  // The button that had the focus cannot keep it.
  expect(document.activeElement).toBe(confirmation());
  await userEvent.keyboard(' ');
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(answers.store.mock.lastCall?.[0].moneyIn).toBe('true');
});

test('"Importar" in the menu starts again when a result is shown, and before that changes nothing', async () => {
  await openColumns();
  const inMenu = () => userEvent.click(screen.getByRole('link', { name: messages.navigation.entries.import }));
  await inMenu();
  expect(screen.getByText('extrato.csv')).toBeDefined();
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  for (const round of [1, 2]) {
    await inMenu();
    await screen.findByText(messages.file.none);
    expect(screen.queryByRole('heading', { name: resultCopy.heading })).toBeNull();
    expect(document.activeElement).toBe(screen.getByRole('main'));
    await userEvent.upload(await fileField(), FILE);
    await userEvent.click(button(fileCopy.submit));
    await stepHeading(copy.heading);
    await userEvent.click(button(copy.submit));
    await stepHeading(resultCopy.heading);
    expect(answers.store).toHaveBeenCalledTimes(1 + round);
  }
});

test('in a narrow window, "Importar" pressed again closes the menu', async () => {
  await openColumns();
  const menu = button(messages.shell.menu);
  await userEvent.click(menu);
  expect(menu.getAttribute('aria-expanded')).toBe('true');
  await userEvent.click(screen.getByRole('link', { name: messages.navigation.entries.import }));
  expect(menu.getAttribute('aria-expanded')).toBe('false');
});

test('without accounts the first run takes its place; a list that fails can be asked for again', async () => {
  answers.accounts.mockImplementationOnce(() => json(200, []));
  open();
  await screen.findByText('início');
  cleanup();
  answers.accounts.mockImplementationOnce(() => problem(500, 'unexpected_error'));
  open();
  await userEvent.click(await screen.findByRole('button', { name: messages.errors.retry }));
  await fileField();
});

const REMEMBERED = { ...PROPOSED, date_column: 'Data valor' };
/** What the application answers when the remembered mapping fits the file. */
const FITS: ImportPreview = { ...PREVIEW, proposed_mapping: undefined, remembered_mapping: REMEMBERED };
const facts = () =>
  [...document.querySelectorAll('.mapping > div')].map((fact) => [...fact.children].map(({ textContent }) => textContent));

test('S-002/AC-4: the remembered mapping is shown in words, no column is asked, and she imports', async () => {
  answers.preview.mockImplementation(() => json(200, FITS));
  await readFile();
  const heading = await screen.findByRole('heading', { level: 2, name: '2. A usar o mapeamento guardado para esta conta' });
  expect(document.activeElement).toBe(heading);
  expect(facts()).toEqual([
    ['Linha de cabeçalho', '13'],
    ['Data', 'Data valor'],
    ['Descrição', 'Descrição'],
    ['Montante', 'Montante'],
    ['Sinal', 'Os valores negativos são despesas'],
  ]);
  expect(screen.getByRole('table', { name: copy.reading })).toBeDefined();
  expect(screen.queryByRole('combobox', { name: copy.date })).toBeNull();
  expect(answers.preview).toHaveBeenCalledTimes(1);
  expect(answers.preview.mock.calls[0]![0].mapping).toBeUndefined();
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  // What she saw is what is sent, whatever another window remembered meanwhile.
  expect(answers.store.mock.calls[0]![0]).toMatchObject({ mapping: REMEMBERED, moneyIn: undefined });
});

test('SP-007 Behavior 6: "Mapear de novo" opens the columns, with those remembered already chosen', async () => {
  answers.preview.mockImplementation(() => json(200, FITS));
  await readFile();
  await userEvent.click(await screen.findByRole('button', { name: 'Mapear de novo' }));
  expect(document.activeElement).toBe(screen.getByRole('heading', { level: 2, name: copy.heading }));
  expect(screen.getByText(copy.remapping)).toBeDefined();
  expect(select(copy.date).value).toBe('Data valor');
  // SP-007/TC-3: another date column, and back.
  const warning = 'Na última importação desta conta, a data veio da coluna «Data valor».';
  expect(screen.queryByText(new RegExp(warning))).toBeNull();
  await userEvent.selectOptions(select(copy.date), 'Data lançamento');
  const said = await screen.findByText((_text, element) => element?.tagName === 'P' && element.textContent!.startsWith(warning));
  expect(said.closest('[role="status"]')).not.toBeNull();
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  expect(document.querySelector('.fields__note')).toBeNull();
  await userEvent.selectOptions(select(copy.date), 'Data lançamento');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  expect(answers.store.mock.calls[0]![0].mapping).toEqual(PROPOSED);
});

test('S-002/AC-5: the layout changed: told, asked again with the new proposal chosen, nothing imported', async () => {
  answers.preview.mockImplementation(() =>
    json(200, { ...PREVIEW, layout_changed: true, remembered_mapping: { ...REMEMBERED, date_column: 'Dia' } }),
  );
  await readFile();
  expect((await screen.findByText(copy.layoutChanged)).closest('[role="status"]')!.className).toContain('warning');
  expect(select(copy.date).value).toBe('Data lançamento');
  // The remembered column is not in this file: there is nothing to compare with.
  expect(document.querySelector('.fields__note')).toBeNull();
  expect(answers.store).not.toHaveBeenCalled();
});

test('SP-007 Behavior 4: a remembered mapping and a file that is mostly money in: she confirms it', async () => {
  answers.preview.mockImplementation(() => json(200, { ...FITS, mostly_money_in: true }));
  await readFile();
  await screen.findByText(messages.import.moneyIn.title);
  expect(button(copy.submit).disabled).toBe(true);
  await userEvent.click(screen.getByRole('checkbox', { name: messages.import.moneyIn.confirm }));
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  expect(answers.store.mock.calls[0]![0].moneyIn).toBe('true');
});

test('SP-007/TC-4: an import that fails after she left is told where she is, until she closes it', async () => {
  const { answer, arrive } = held();
  answers.store.mockReturnValueOnce(answer);
  await readFile();
  await userEvent.click(await screen.findByRole('button', { name: copy.submit }));
  await userEvent.click(screen.getByRole('link', { name: messages.product.name }));
  await screen.findByText('início');
  arrive(problem(500, 'unexpected_error'));
  const said = await screen.findByRole('alert');
  expect(said.textContent).toContain(
    'Não foi possível importar o ficheiro «extrato.csv». Tente de novo: os movimentos que já existirem não são repetidos.',
  );
  await userEvent.click(screen.getByRole('button', { name: messages.message.close }));
  expect(screen.queryByRole('alert')).toBeNull();
  expect(document.activeElement).toBe(screen.getByRole('main'));
});

const { sign } = copy;
const signBox = () => screen.getByRole<HTMLInputElement>('checkbox', { name: sign.label });
/** One purchase of a card, positive in the file, and one payment. */
const cardPreview = (positive: boolean): ImportPreview => ({
  ...PREVIEW,
  proposed_mapping: { ...PROPOSED, positive_is_spending: true },
  mostly_money_in: !positive,
  interpreted_rows: [1000, 1200, -3000].map((cents, index) => ({
    row_number: 14 + index,
    movement_date: '2026-03-05',
    description: `LOJA ${index}`,
    amount_cents: positive ? -cents : cents,
    direction: cents > 0 === positive ? 'out' : 'in',
  })),
});
const sides = () => document.querySelector('.reading__sides')!.textContent;
const readingAmounts = () =>
  [...screen.getByRole('table', { name: copy.reading }).querySelectorAll('.amount')].map(({ textContent }) => textContent);

test('S-005/AC-2: the sign proposed for a card is checked, explained, shown in each row, and can be changed', async () => {
  answers.preview.mockImplementation(({ mapping: sent }) => json(200, cardPreview(sent?.positive_is_spending ?? true)));
  await readFile();
  await screen.findByText(sign.proposed);
  expect(signBox().checked).toBe(true);
  expect(document.getElementById(signBox().getAttribute('aria-describedby')!)!.textContent).toBe(sign.proposed);
  expect(readingAmounts()).toEqual(['Saída -10,00 €', 'Saída -12,00 €', 'Entrada 30,00 €']);
  expect(sides()).toBe('Nestas linhas: 2 saídas e 1 entrada.');
  expect(screen.queryByText(messages.import.moneyIn.title)).toBeNull();

  // Cleared: the reading follows, is announced, and she has to confirm.
  await userEvent.click(signBox());
  await waitFor(() => expect(sides()).toBe('Nestas linhas: 1 saída e 2 entradas.'));
  expect(document.querySelector('.reading__sides')!.getAttribute('role')).toBe('status');
  expect(readingAmounts()[0]).toBe('Entrada 10,00 €');
  expect(screen.queryByText(sign.proposed)).toBeNull();
  expect(screen.getByText(/^Se for um extrato de cartão de crédito, importe-o numa conta do tipo «Cartão de crédito»/)).toBeDefined();
  expect(button(copy.submit).disabled).toBe(true);

  await userEvent.click(signBox());
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  expect(answers.store.mock.calls[0]![0].mapping).toEqual({ ...PROPOSED, positive_is_spending: true });
});

test('SP-011 Behavior 2: the remembered sign is said in words, and nothing is proposed again', async () => {
  answers.preview.mockImplementation(() =>
    json(200, { ...cardPreview(true), proposed_mapping: undefined, remembered_mapping: { ...PROPOSED, positive_is_spending: true } }),
  );
  await readFile();
  await screen.findByRole('button', { name: 'Mapear de novo' });
  expect(facts().at(-1)).toEqual(['Sinal', 'Os valores positivos são despesas']);
  await userEvent.click(button('Mapear de novo'));
  expect(signBox().checked).toBe(true);
  expect(screen.queryByText(sign.proposed)).toBeNull();
});

const { otherAccount, notRemembered, moneyIn } = messages.import;
type Found = NonNullable<ImportPreview['found_in_other_account']>;
const FOUND: Found = {
  account_id: 'ordem',
  account_name: 'À <i>ordem</i>',
  row_count: 42,
  file_row_count: 45,
  confirmation_required: true,
  import_id: 'engano',
  import_file_name: 'março <b>1</b>.csv',
  import_row_count: 42,
  import_count: 1,
  imported_at: new Date(2026, 3, 2, 10).toISOString(),
};
const otherBox = () => screen.getByRole<HTMLInputElement>('checkbox', { name: otherAccount.confirm });
const WAYS_OUT =
  'Se este ficheiro é de «Conta», o engano foi nessa importação: elimine-a primeiro no Histórico e volte aqui para importar este ficheiro. Abrir o Histórico' +
  'Se este ficheiro é de «À <i>ordem</i>», troque a conta em «1. Ficheiro», em cima.' +
  'Se o importar aqui sem fazer nada disto, os mesmos movimentos ficam contados duas vezes.';
const BASES: [string, () => ImportPreview][] = [
  ['with the columns proposed', () => PREVIEW],
  ['with a remembered mapping', () => FITS],
  ['with another layout', () => ({ ...PREVIEW, layout_changed: true, remembered_mapping: { ...REMEMBERED, date_column: 'Dia' } })],
];
/** What is in the step besides the warning, its box and "Importar". */
const rest = () => document.querySelectorAll('.step table, .step select, .step .sign, .step .mapping, .step .note:not(.step__actions *)');
const inStep = () => [...rest()].filter((element) => !element.closest('form'));

test.each(BASES)('SP-019/TC-4: a file that is in another account, %s: only that at first, then the rest', async (_what, base) => {
  answers.preview.mockImplementation(() => json(200, { ...base(), found_in_other_account: FOUND, mostly_money_in: true }));
  await readFile();
  await screen.findByRole('button', { name: copy.submit });
  const warning = document.getElementById(otherBox().getAttribute('aria-describedby')!)!;
  expect(warning.textContent).toBe(
    'Atenção:As linhas deste ficheiro já estão na conta «À <i>ordem</i>».' +
      '42 das 45 linhas entraram com o ficheiro «março <b>1</b>.csv», importado em 02/04/2026.' +
      WAYS_OUT,
  );
  expect([...warning.querySelectorAll('bdi')].map(({ textContent }) => textContent)).toEqual([
    FOUND.account_name,
    FOUND.import_file_name,
    'Conta',
    FOUND.account_name,
  ]);
  expect(screen.getByRole('link', { name: 'Abrir o Histórico' }).getAttribute('href')).toBe('/historico');
  expect(inStep()).toHaveLength(0);
  expect(screen.queryByText(copy.layoutChanged)).toBeNull();
  expect(screen.queryByText(moneyIn.title)).toBeNull();
  expect(screen.queryByRole('button', { name: 'Mapear de novo' })).toBeNull();
  expect(button(copy.submit).disabled).toBe(true);
  // One thing to do, and it is the one in sight.
  expect(screen.getByText('Para importar, leia primeiro o aviso e confirme.')).toBeDefined();
  expect(screen.queryByText(otherAccount.opened)).toBeNull();

  await userEvent.click(otherBox());
  expect(document.activeElement).toBe(otherBox());
  expect(screen.getByText('Já pode ver como o ficheiro vai ser lido.').getAttribute('role')).toBe('status');
  expect(inStep().length).toBeGreaterThan(2);
  expect(button(copy.submit).disabled).toBe(true);
  // The box cleared again hides nothing.
  await userEvent.click(otherBox());
  expect(inStep().length).toBeGreaterThan(2);
  expect(screen.getByText('Para importar, leia primeiro os 2 avisos e confirme cada um.')).toBeDefined();
  await userEvent.click(otherBox());
  await userEvent.click(screen.getByRole('checkbox', { name: moneyIn.confirm }));
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  expect(answers.store.mock.calls[0]![0]).toMatchObject({ moneyIn: 'true', otherAccount: 'true' });
});

test('SP-019 Behavior 4: once confirmed, "Mapear de novo" does not ask the same again', async () => {
  answers.preview.mockImplementation(() => json(200, { ...FITS, found_in_other_account: FOUND }));
  await readFile();
  await screen.findByRole('button', { name: copy.submit });
  await userEvent.click(otherBox());
  await userEvent.click(button('Mapear de novo'));
  expect(select(copy.date).value).toBe('Data valor');
  expect(otherBox().checked).toBe(true);
});

const CHANCE = 'Se for coincidência, como a mesma comissão no mesmo dia, continue.';
const WRONG =
  'Se forem os mesmos movimentos, ficariam contados duas vezes: elimine no Histórico a importação que estiver na conta errada, ou troque a conta em «1. Ficheiro», em cima. Abrir o Histórico';
test.each([
  [1, 14, 1, 1, '1 linha deste ficheiro já está na conta', '1 das 14 linhas entrou com o ficheiro «março <b>1</b>.csv», importado em 02/04/2026.'],
  [1, 1, 1, 1, '1 linha deste ficheiro já está na conta', 'Entrou com o ficheiro «março <b>1</b>.csv», importado em 02/04/2026.'],
  [2, 28, 2, 1, '2 linhas deste ficheiro já estão na conta', '2 das 28 linhas entraram com o ficheiro «março <b>1</b>.csv», importado em 02/04/2026.'],
  [3, 28, 3, 1, '3 linhas deste ficheiro já estão na conta', '3 das 28 linhas entraram com o ficheiro «março <b>1</b>.csv», importado em 02/04/2026.'],
  [6, 14, 6, 1, '6 linhas deste ficheiro já estão na conta', '6 das 14 linhas entraram com o ficheiro «março <b>1</b>.csv», importado em 02/04/2026.'],
  [6, 14, 4, 2, '6 linhas deste ficheiro já estão na conta', '6 das 14 linhas entraram com 2 importações. A que trouxe mais, 4, foi a do ficheiro «março <b>1</b>.csv», importado em 02/04/2026.'],
])('SP-019/TC-2, SP-020/TC-9: %i of %i rows in another account, %i of one of %i imports: told, by chance only up to two, and nothing to confirm', async (row_count, file_row_count, import_row_count, import_count, title, rows) => {
  for (const [, base] of BASES) {
    answers.preview.mockImplementation(() =>
      json(200, {
        ...base(),
        found_in_other_account: { ...FOUND, row_count, file_row_count, import_row_count, import_count, confirmation_required: false },
      }),
    );
    await readFile();
    await screen.findByRole('button', { name: copy.submit });
    const said = screen.getByText((_text, element) => element?.className === 'message__title' && element.textContent!.startsWith(title));
    expect(said.closest('.message')!.className).toContain('info');
    expect(said.closest('.message')!.textContent).toBe(`Informação:${title} «À <i>ordem</i>».${rows}${row_count <= 2 ? CHANCE : ''}${WRONG}`);
    expect(screen.queryByRole('checkbox', { name: otherAccount.confirm })).toBeNull();
    expect(inStep().length).toBeGreaterThan(2);
    expect(button(copy.submit).disabled).toBe(false);
    cleanup();
  }
});

test('the rows of a year came with twelve imports: all of them are the mistake, and none is said to have most', async () => {
  answers.preview.mockImplementation(() =>
    json(200, {
      ...PREVIEW,
      found_in_other_account: { ...FOUND, row_count: 72, file_row_count: 72, import_row_count: 6, import_count: 12 },
    }),
  );
  await readFile();
  await screen.findByRole('button', { name: copy.submit });
  const { textContent } = document.getElementById(otherBox().getAttribute('aria-describedby')!)!;
  expect(textContent).toContain(
    '72 das 72 linhas entraram com 12 importações. A que trouxe mais, 6, foi a do ficheiro «março <b>1</b>.csv», importado em 02/04/2026.',
  );
  expect(textContent).toContain('o engano foi nessas 12 importações: elimine-as primeiro no Histórico');
});

test('SP-019 Behavior 4: with another column chosen the warning comes first, and hides nothing', async () => {
  await openColumns();
  answers.preview.mockImplementation(() => json(200, { ...PREVIEW, found_in_other_account: FOUND }));
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  await waitFor(() => expect(otherBox().disabled).toBe(false));
  expect(document.querySelector('.panel:last-of-type .step')!.firstElementChild!.contains(otherBox())).toBe(true);
  expect(select(copy.date).value).toBe('Data valor');
  expect(document.activeElement).toBe(select(copy.date));
  expect(button(copy.submit).disabled).toBe(true);
  expect(screen.queryByText(otherAccount.opened)).toBeNull();
});

test.each(BASES)('SP-019 Behavior 4: refused because the file is in another account, %s: the warning first, the focus on its box', async (_what, base) => {
  answers.preview.mockImplementation(() => json(200, base()));
  answers.store.mockImplementationOnce(() => problem(409, 'found_in_other_account'));
  await readFile();
  await screen.findByRole('button', { name: copy.submit });
  const before = inStep().length;
  answers.preview.mockImplementation(() => json(200, { ...base(), found_in_other_account: FOUND }));
  await userEvent.click(button(copy.submit));
  await waitFor(() => expect(document.activeElement).toBe(otherBox()));
  expect(inStep()).toHaveLength(before);
  expect(screen.queryByRole('alert')).toBeNull();
  await userEvent.click(otherBox());
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
});

test.each([
  ['another account', { account_id: 'casa', account_name: 'Casa', import_id: 'casa-1' }],
  ['another import of the same account', { import_id: 'outro', import_file_name: 'outro.csv' }],
])('SP-019 Behavior 3: a confirmation is of one import: with another column the file matches %s, and it is asked again', async (_what, other) => {
  answers.preview.mockImplementation(({ mapping: sent }) =>
    json(200, {
      ...PREVIEW,
      found_in_other_account: sent?.date_column === 'Data valor' ? { ...FOUND, ...other } : FOUND,
    }),
  );
  await readFile();
  await screen.findByRole('button', { name: copy.submit });
  await userEvent.click(otherBox());
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  await waitFor(() => expect(otherBox().checked).toBe(false));
  const said = { ...FOUND, ...other };
  const warning = document.getElementById(otherBox().getAttribute('aria-describedby')!)!;
  expect(warning.textContent).toContain(`já estão na conta «${said.account_name}»`);
  expect(warning.textContent).toContain(`com o ficheiro «${said.import_file_name}»`);
  await waitFor(() => expect(otherBox().disabled).toBe(false));
  expect(button(copy.submit).disabled).toBe(true);
  // The columns stay in sight, and what she confirms now is what is sent.
  expect(select(copy.date).value).toBe('Data valor');
  await userEvent.click(otherBox());
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  expect(answers.store.mock.lastCall![0].otherAccount).toBe('true');
});

test('SP-019 Behavior 3: another column and the same import: what she confirmed stays', async () => {
  answers.preview.mockImplementation(() => json(200, { ...PREVIEW, found_in_other_account: FOUND }));
  await readFile();
  await screen.findByRole('button', { name: copy.submit });
  await userEvent.click(otherBox());
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  expect(otherBox().checked).toBe(true);
});

test('SP-019 Behavior 3: confirmed for one import, then "Mapear de novo" and a column that matches another: asked again', async () => {
  answers.preview.mockImplementation(({ mapping: sent }) =>
    json(200, { ...FITS, found_in_other_account: sent ? { ...FOUND, account_id: 'casa', import_id: 'casa-1' } : FOUND }),
  );
  await readFile();
  await screen.findByRole('button', { name: copy.submit });
  await userEvent.click(otherBox());
  await userEvent.click(button('Mapear de novo'));
  expect(otherBox().checked).toBe(true);
  await userEvent.selectOptions(select(copy.date), 'Data lançamento');
  await waitFor(() => expect(otherBox().checked).toBe(false));
  expect(button(copy.submit).disabled).toBe(true);
});

const OTHER_COLUMN =
  'Escolheu outra coluna do montante. Indique outra vez se, nela, os valores positivos são despesas.';
test('SP-019/TC-5: another amount column clears the sign, and says so until she touches it', async () => {
  await openColumns();
  // Clear before and after: nothing changed.
  await userEvent.selectOptions(select(copy.amount), 'Saldo');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  expect(screen.queryByText(OTHER_COLUMN)).toBeNull();
  await userEvent.click(signBox());
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  const region = document.querySelector('.sign__said')!;
  expect(region.getAttribute('role')).toBe('status');
  await userEvent.selectOptions(select(copy.amount), 'Montante');
  await screen.findByText(OTHER_COLUMN);
  // It came into a region that was already there: it is announced.
  expect(region.textContent).toBe(OTHER_COLUMN);
  expect(signBox().checked).toBe(false);
  expect(signBox().getAttribute('aria-describedby')).toBe(region.id);
  expect(document.activeElement).toBe(select(copy.amount));
  // Another date is not an answer.
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  expect(region.textContent).toBe(OTHER_COLUMN);
  await userEvent.click(signBox());
  expect(region.textContent).toBe('');
});

test('SP-019 Behavior 5: what the file tells about the new column takes the place of the sentence; a choice cleared says it too', async () => {
  answers.preview.mockImplementation(({ mapping: sent }) => json(200, cardPreview(sent?.positive_is_spending ?? true)));
  await openColumns();
  expect(signBox().checked).toBe(true);
  await userEvent.selectOptions(select(copy.amount), 'Saldo');
  await screen.findByText(sign.proposed);
  expect(screen.queryByText(OTHER_COLUMN)).toBeNull();
  cleanup();

  answers.preview.mockImplementation(({ mapping: sent }) =>
    json(200, sent?.positive_is_spending === undefined ? UNDECIDED : cardPreview(sent.positive_is_spending)),
  );
  await openColumns();
  await userEvent.click(screen.getByRole('radio', { name: 'Despesas' }));
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  await userEvent.selectOptions(select(copy.amount), 'Saldo');
  await screen.findByText(OTHER_COLUMN);
  const question = within(screen.getByRole('group', { name: copy.sign.question }));
  expect(question.queryAllByRole('radio', { checked: true })).toHaveLength(0);
  await userEvent.click(screen.getByRole('radio', { name: 'Dinheiro recebido' }));
  expect(screen.queryByText(OTHER_COLUMN)).toBeNull();
});

const WITHOUT_SIGN: ColumnMapping = { ...PROPOSED, positive_is_spending: undefined };
const UNDECIDED: ImportPreview = {
  ...PREVIEW,
  proposed_mapping: WITHOUT_SIGN,
  interpreted_rows: undefined,
  mostly_money_in: undefined,
  sign_undecided: true,
};

test('QA 2: a file that does not show the sign: neither side is chosen, and nothing is imported before she says', async () => {
  answers.preview.mockImplementation(({ mapping: sent }) =>
    json(200, sent?.positive_is_spending === undefined ? UNDECIDED : cardPreview(sent.positive_is_spending)),
  );
  await readFile();
  const question = await screen.findByRole('group', { name: 'Neste ficheiro, os valores positivos são' });
  expect(document.getElementById(question.getAttribute('aria-describedby')!)!.textContent).toBe(sign.why);
  const options = within(question).getAllByRole<HTMLInputElement>('radio');
  expect(options.map(({ checked }) => checked)).toEqual([false, false]);
  expect(screen.queryByRole('checkbox')).toBeNull();
  expect(screen.queryByRole('table', { name: copy.reading })).toBeNull();
  expect(button(copy.submit).disabled).toBe(true);
  expect(screen.getByText(sign.missing)).toBeDefined();

  await userEvent.click(screen.getByRole('radio', { name: 'Dinheiro recebido' }));
  await screen.findByText(moneyIn.title);
  // It names the choice that is in sight, and not a box that is not.
  expect(screen.getByText(moneyIn.card.choice)).toBeDefined();
  await userEvent.click(screen.getByRole('radio', { name: 'Despesas' }));
  await waitFor(() => expect(sides()).toBe('Nestas linhas: 2 saídas e 1 entrada.'));
  // Another date keeps what she said; another column of amounts is another question.
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  expect(answers.preview.mock.lastCall![0].mapping).toMatchObject({ date_column: 'Data valor', positive_is_spending: true });
  await userEvent.selectOptions(select(copy.amount), 'Saldo');
  await waitFor(() => expect(answers.preview.mock.lastCall![0].mapping).not.toHaveProperty('positive_is_spending'));
  await waitFor(() => expect(screen.getByText(sign.missing)).toBeDefined());
  await userEvent.click(screen.getByRole('radio', { name: 'Despesas' }));
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  expect(answers.store.mock.calls[0]![0].mapping!.positive_is_spending).toBe(true);
});

test('columns chosen by hand: the sign that the file tells comes with the answer', async () => {
  answers.preview.mockImplementation(({ mapping: sent }) =>
    json(200, sent ? cardPreview(true) : { ...PREVIEW, proposed_mapping: undefined, interpreted_rows: undefined }),
  );
  await openColumns();
  await userEvent.selectOptions(select(copy.date), 'Data lançamento');
  await userEvent.selectOptions(select(copy.description), 'Descrição');
  await userEvent.selectOptions(select(copy.amount), 'Montante');
  await screen.findByText(sign.proposed);
  expect(signBox().checked).toBe(true);
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  expect(answers.store.mock.calls[0]![0].mapping).toEqual({ ...PROPOSED, positive_is_spending: true });
});

test('review 3: the layout changed, and the sign of the file is not the one remembered: she is told', async () => {
  answers.preview.mockImplementation(() =>
    json(200, { ...PREVIEW, layout_changed: true, remembered_mapping: { ...REMEMBERED, date_column: 'Dia', positive_is_spending: true } }),
  );
  await readFile();
  const said = await screen.findByText(sign.otherThanBefore.received);
  expect(signBox().getAttribute('aria-describedby')).toBe(said.parentElement!.id);
  await userEvent.click(signBox());
  expect(screen.queryByText(sign.otherThanBefore.received)).toBeNull();
});

test.each(['column_without_name', 'column_name_repeated', 'column_name_like_data'] as const)(
  'review 2: columns that cannot be remembered (%s): why, before and after importing',
  async (reason) => {
    answers.preview.mockImplementation(() => json(200, { ...PREVIEW, mapping_not_remembered: reason }));
    answers.store.mockImplementation(() => json(201, { ...stored(42), mapping_not_remembered: reason }));
    await openColumns();
    expect(screen.getByText(notRemembered[reason])).toBeDefined();
    await userEvent.click(button(copy.submit));
    await screen.findByText('42 movimentos importados.');
    expect(screen.getByText(notRemembered[reason])).toBeDefined();
  },
);

test('QA 4: with a remembered mapping, the warning says how to correct the sign, and names no box that is not there', async () => {
  answers.preview.mockImplementation(() => json(200, { ...FITS, mostly_money_in: true }));
  await readFile();
  const warning = (await screen.findByText(moneyIn.title)).closest('[role=status]')!;
  expect(warning.textContent).toContain('prima «Mapear de novo», em baixo, e corrija-o');
  expect(warning.textContent).not.toContain(sign.label);
  expect(button('Mapear de novo')).toBeDefined();
});

test('QA 5: the account in the address is the one chosen; an unknown one is not', async () => {
  answers.accounts.mockImplementation(() => json(200, [account('Conta'), account('Cartão')]));
  open('/importar?account_id=Cart%C3%A3o');
  await waitFor(() => expect(select(fileCopy.account).value).toBe('Cartão'));
  cleanup();
  open('/importar?account_id=antiga');
  await fileField();
  expect(select(fileCopy.account).value).toBe('');
});

test('a file of a checking account in a card account, never imported before: she is told what it looks like', async () => {
  answers.accounts.mockImplementation(() => json(200, [{ ...account('Cartão <b>B</b>'), type: 'credit_card' }]));
  await openColumns();
  const said = document.getElementById(signBox().getAttribute('aria-describedby')!)!;
  expect(said.textContent).toBe(
    'Neste ficheiro a maioria dos valores é negativa, como num extrato da conta à ordem. ' +
      'Confirme que é mesmo o extrato de «Cartão <b>B</b>»; se não for, troque a conta em «1. Ficheiro», em cima.',
  );
  expect(said.getAttribute('role')).toBe('status');
  cleanup();
  answers.accounts.mockImplementation(() => json(200, [account('Conta')]));
  await openColumns();
  expect(signBox().getAttribute('aria-describedby')).toBeNull();
});

test('QA 9: the account was deleted in another window: said beside it, and in the step of the columns', async () => {
  answers.accounts.mockImplementation(() => json(200, [account('Conta'), account('Outra')]));
  open('/importar?account_id=Conta');
  const accountField = await screen.findByRole<HTMLSelectElement>('combobox', { name: fileCopy.account });
  answers.preview.mockImplementationOnce(() => problem(404, 'not_found'));
  await userEvent.upload(screen.getByLabelText(fileCopy.field), FILE);
  await userEvent.click(screen.getByRole('button', { name: fileCopy.submit }));
  expect((await screen.findByRole('alert')).textContent).toBe('Esta conta já não existe. Escolha outra.');
  expect(document.activeElement).toBe(accountField);
  await userEvent.selectOptions(accountField, 'Outra');
  await userEvent.click(screen.getByRole('button', { name: fileCopy.submit }));
  answers.store.mockImplementationOnce(() => problem(404, 'not_found'));
  await userEvent.click(await screen.findByRole('button', { name: copy.submit }));
  expect((await screen.findByRole('alert')).textContent).toContain(
    'Esta conta já não existe: foi eliminada noutra janela. Escolha outra em «1. Ficheiro», em cima.',
  );
});

// SP-005: Excel files, another header row, and debit and credit apart.

test('S-002/AC-1: the field asks for CSV or Excel, and offers both', async () => {
  open();
  const input = await fileField();
  expect(input.accept.split(',')).toEqual(expect.arrayContaining(['.csv', '.xlsx', '.xls']));
  expect(screen.getByText('Ficheiro de extrato (CSV ou Excel)')).toBeDefined();
});

const headerButton = () => button(copy.header.wrong);
const line = (row: number) => screen.getByRole<HTMLInputElement>('radio', { name: new RegExp(`^Linha ${row}: `) });
const OTHER_HEADER: ImportPreview = {
  ...PREVIEW,
  header_row: 9,
  columns: ['Período', 'De', 'Moeda'],
  sample_rows: [['x', 'y', 'z']],
  ignored_line_count: 7,
  proposed_mapping: undefined,
  interpreted_rows: undefined,
  readable_row_count: undefined,
};

test('S-002/AC-2: she chooses another line as the header: its columns come, and the focus stays on the list', async () => {
  await openColumns();
  expect(screen.queryByRole('radio', { name: /^Linha/ })).toBeNull();
  expect(headerButton().getAttribute('aria-expanded')).toBe('false');
  await userEvent.click(headerButton());
  expect(headerButton().getAttribute('aria-expanded')).toBe('true');
  expect(screen.getByRole('group', { name: 'Linha de cabeçalho' })).toBeDefined();
  expect(line(13).checked).toBe(true);
  expect(line(9).closest('label')!.textContent).toBe('Linha 9: Período · ••-••-•••• · EUR');

  const slow = held();
  answers.preview.mockReturnValueOnce(slow.answer);
  await userEvent.click(line(9));
  expect(line(9).checked).toBe(true);
  expect(answers.preview.mock.lastCall?.[0]).toMatchObject({ headerRow: '9', mapping: undefined });
  expect(button(copy.submit).disabled).toBe(true);
  expect(select(copy.date).disabled).toBe(true);
  expect(screen.getByText(copy.header.reading)).toBeDefined();
  slow.arrive(json(200, OTHER_HEADER));
  await screen.findByText('O cabeçalho é agora a linha 9.');
  expect(document.activeElement).toBe(line(9));
  expect(screen.getByText(copy.unknown)).toBeDefined();
  expect(select(copy.date).value).toBe('');
  expect(within(select(copy.date)).getAllByRole('option').map(({ textContent }) => textContent)).toEqual([
    copy.choose,
    'Período',
    'De',
    'Moeda',
  ]);

  // What is sent from now on is of that line.
  for (const [name, column] of [[copy.date, 'Período'], [copy.description, 'De'], [copy.amount, 'Moeda']] as const) {
    await userEvent.selectOptions(select(name), column);
  }
  expect(answers.preview.mock.lastCall?.[0]).toMatchObject({ mapping: { header_row: 9 } });
  expect(answers.preview.mock.lastCall?.[0]).not.toHaveProperty('headerRow');

  // Back to the one the application found: nothing is chosen for it.
  await userEvent.click(line(13));
  await waitFor(() => expect(select(copy.date).value).toBe('Data lançamento'));
  expect(answers.preview.mock.lastCall?.[0]).not.toHaveProperty('headerRow');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
});

test('the sign she chose for one header is not sent with another: that line has its own', async () => {
  const other: ImportPreview = {
    ...PREVIEW,
    header_row: 9,
    proposed_mapping: { ...PROPOSED, header_row: 9 },
  };
  answers.preview.mockImplementation(({ headerRow }) => json(200, headerRow === '9' ? other : PREVIEW));
  await openColumns();
  await userEvent.click(screen.getByRole('checkbox', { name: sign.label }));
  await waitFor(() => expect(answers.preview.mock.lastCall![0].mapping!.positive_is_spending).toBe(true));
  await userEvent.click(headerButton());
  await userEvent.click(line(9));
  await screen.findByText('O cabeçalho é agora a linha 9.');
  await userEvent.click(button(copy.submit));
  await screen.findByText('42 movimentos importados.');
  expect(answers.store.mock.lastCall![0].mapping).toMatchObject({ header_row: 9, positive_is_spending: false });
});

test('a header line that cannot be used leaves everything as it was, and says so beside the list', async () => {
  await openColumns();
  await userEvent.click(headerButton());
  answers.preview.mockImplementationOnce(() => problem(422, 'header_missing'));
  await userEvent.click(line(9));
  expect((await screen.findByRole('alert')).textContent).toContain(problems.header_missing);
  expect(line(13).checked).toBe(true);
  expect(select(copy.date).value).toBe('Data lançamento');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
});

test('without another line that can be the header, she is told what to do', async () => {
  answers.preview.mockImplementation(() => json(200, { ...PREVIEW, header_candidates: CANDIDATES.slice(1) }));
  await openColumns();
  await userEvent.click(headerButton());
  expect(screen.getByText(copy.header.none)).toBeDefined();
  expect(screen.queryByRole('radio', { name: /^Linha/ })).toBeNull();
});

const TWO = {
  ...mapping('Data', 'Descrição', ''),
  amount_mode: 'debit_credit',
  amount_column: undefined,
  debit_column: 'Débito',
  credit_column: 'Crédito',
} as const satisfies ColumnMapping;
const TWO_COLUMNS: ImportPreview = {
  ...PREVIEW,
  columns: ['Data', 'Descrição', 'Débito', 'Crédito', 'Saldo'],
  sample_rows: [['05-03-2026', 'FARMÁCIA  SÃO JOÃO', '1234,56', '', '10,00']],
  proposed_mapping: TWO,
};
const mode = (name: string) => screen.getByRole<HTMLInputElement>('radio', { name });

test('S-002/AC-3: debit and credit in two columns: proposed, without a sign to choose, and sent', async () => {
  answers.preview.mockImplementation(() => json(200, TWO_COLUMNS));
  await openColumns();
  expect(mode(copy.amountMode.debit_credit).checked).toBe(true);
  expect(select(copy.debit).value).toBe('Débito');
  expect(select(copy.credit).value).toBe('Crédito');
  expect(screen.queryByRole('combobox', { name: copy.amount })).toBeNull();
  expect(screen.queryByRole('checkbox', { name: copy.sign.label })).toBeNull();
  expect(screen.getByRole('columnheader', { name: 'Débito Débito' })).toBeDefined();
  expect(screen.getByRole('columnheader', { name: 'Crédito Crédito' })).toBeDefined();

  await userEvent.selectOptions(select(copy.credit), 'Débito');
  expect(screen.getByRole('alert').textContent).toBe('Escolha quatro colunas diferentes.');
  expect(select(copy.credit).getAttribute('aria-invalid')).toBe('true');
  await userEvent.selectOptions(select(copy.credit), 'Crédito');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  await userEvent.click(button(copy.submit));
  await stepHeading(resultCopy.heading);
  expect(answers.store.mock.lastCall?.[0].mapping).toEqual(JSON.parse(JSON.stringify(TWO)));
});

test('SP-005/TC-7: "Débito" as the only amount is refused beside it, and the other choice solves it', async () => {
  answers.preview.mockImplementation(({ mapping: sent }) =>
    sent?.amount_mode === 'signed' ? problem(422, 'debit_credit_columns') : json(200, TWO_COLUMNS),
  );
  await openColumns();
  await userEvent.click(mode(copy.amountMode.signed));
  expect(button(copy.submit).disabled).toBe(true);
  await userEvent.selectOptions(select(copy.amount), 'Débito');
  expect((await screen.findByRole('alert')).textContent).toBe(problems.debit_credit_columns);
  expect(select(copy.amount).getAttribute('aria-invalid')).toBe('true');
  expect(screen.queryByRole('button', { name: messages.errors.retry })).toBeNull();
  expect(button(copy.submit).disabled).toBe(true);

  // What the two columns were is still there.
  await userEvent.click(mode(copy.amountMode.debit_credit));
  expect(select(copy.debit).value).toBe('Débito');
  await waitFor(() => expect(button(copy.submit).disabled).toBe(false));
  expect(screen.queryByRole('alert')).toBeNull();
});

test('two columns the wrong way round ask for a confirmation that speaks of them', async () => {
  answers.preview.mockImplementation(() => json(200, { ...TWO_COLUMNS, mostly_money_in: true }));
  await openColumns();
  expect(screen.getByText(messages.import.moneyIn.card.columns)).toBeDefined();
  expect(screen.queryByText(messages.import.moneyIn.debits)).toBeNull();
  expect(button(copy.submit).disabled).toBe(true);
  await userEvent.click(screen.getByRole('checkbox', { name: messages.import.moneyIn.confirm }));
  expect(button(copy.submit).disabled).toBe(false);
});

test('SP-005 Behavior 5a: the remembered mapping names the two columns, and no sign', async () => {
  answers.preview.mockImplementation(() =>
    json(200, { ...TWO_COLUMNS, proposed_mapping: undefined, remembered_mapping: TWO }),
  );
  await readFile();
  await stepHeading(messages.import.remembered.heading);
  expect([...document.querySelectorAll('.mapping dt')].map(({ textContent }) => textContent)).toEqual([
    messages.import.remembered.headerRow,
    'Data',
    'Descrição',
    'Débito',
    'Crédito',
  ]);
  await userEvent.click(button(messages.import.remembered.remap));
  expect(select(copy.credit).value).toBe('Crédito');
});

test.each([
  ['date_unreadable', 'As datas têm de estar como 05-03-2026, 05/03/2026 ou 2026-03-05.'],
  ['amount_unreadable', 'Os montantes têm de estar como 1.234,56 ou 1234.56.'],
  ['description_missing', 'A coluna da descrição está vazia.'],
  ['debit_and_credit_both_filled', copy.nothingReadable.debit_and_credit_both_filled],
] as const)('SP-005/TC-8: no row can be read, most of them for %s: it says why, and nothing is imported', async (reason, text) => {
  const other = reason === 'date_unreadable' ? 'amount_unreadable' : 'date_unreadable';
  answers.preview.mockImplementation(() =>
    json(200, {
      ...PREVIEW,
      readable_row_count: 0,
      interpreted_rows: [other, reason, reason].map((reject_reason, index) => ({ row_number: 14 + index, reject_reason })),
    }),
  );
  await openColumns();
  const said = screen.getAllByRole('status').find(({ textContent }) => textContent?.includes(copy.nothingReadable.title))!;
  expect(said.textContent).toContain(text);
  expect(screen.queryByText(copy.recognised)).toBeNull();
  expect(button(copy.submit).disabled).toBe(true);
});

test('SP-005/TC-8: with the remembered columns too, and she can choose them again', async () => {
  answers.preview.mockImplementation(() =>
    json(200, {
      ...PREVIEW,
      proposed_mapping: undefined,
      remembered_mapping: PROPOSED,
      readable_row_count: 0,
      interpreted_rows: [{ row_number: 14, reject_reason: 'date_unreadable' }],
    }),
  );
  await readFile();
  await stepHeading(messages.import.remembered.heading);
  expect(screen.getByText(copy.nothingReadable.date_unreadable)).toBeDefined();
  expect(button(copy.submit).disabled).toBe(true);
  expect(button(messages.import.remembered.remap).disabled).toBe(false);
});

// QA of cycle 10, findings 3 to 5.

test.each([
  [422, 'file_type_not_accepted', 'xlsx', [problems.password, problems.firstSheet]],
  [422, 'file_not_readable', 'XLS', [problems.password, problems.firstSheet]],
  [422, 'header_missing', 'xlsx', [problems.firstSheet]],
  [413, 'file_too_large', 'xlsx', []],
  [422, 'file_not_readable', 'csv', []],
])('QA 3: %i %s of an .%s says what works in Excel, and only what can be', async (status, code, kind, said) => {
  answers.preview.mockImplementationOnce(() => problem(status, code));
  await readFile(new File(['x'], `extrato.${kind}`));
  const { textContent } = await screen.findByRole('alert');
  expect([problems.password, problems.firstSheet].filter((text) => textContent!.includes(text))).toEqual(said);
});

const leftOutOf = (count: number): Pick<ImportPreview, 'rejected_row_count' | 'rejected_rows'> => ({
  rejected_row_count: count,
  rejected_rows: Array.from({ length: Math.min(count, 100) }, (_, index) => ({
    row_number: 30 + index,
    reason: 'date_unreadable',
    cells: ['16-3-2026', '', `LOJA ${index}`, '-1.00'],
  })),
});
const bar = () => button(copy.submit).closest('.step__actions')!.textContent;

test.each([
  ['asked', PROPOSED, undefined],
  ['remembered', undefined, PROPOSED],
])('QA 4: with the columns %s, rows left out anywhere in the file are told, with which and why', async (_, proposed, remembered) => {
  const preview = { ...PREVIEW, proposed_mapping: proposed, remembered_mapping: remembered };
  answers.preview.mockImplementation(() => json(200, { ...preview, ...leftOutOf(130) }));
  await readFile();
  await screen.findByRole('table', { name: copy.reading });
  expect(bar()).toContain('130 linhas não vão ser importadas.');
  expect(screen.getByText('Aqui estão as primeiras 100.')).toBeDefined();
  expect(tableRows(copy.willBeLeftOut.caption)).toHaveLength(100);
  expect(tableRows(copy.willBeLeftOut.caption)[0]).toEqual(['30', 'Data ilegível', '16-3-2026 · LOJA 0 · -1.00']);
  expect(button(copy.submit).disabled).toBe(false);
});

test('QA 4: nothing is said of a file that is read whole, nor twice of one that cannot be read', async () => {
  answers.preview.mockImplementation(() => json(200, { ...PREVIEW, ...leftOutOf(0) }));
  await openColumns();
  expect(screen.queryByText(copy.willBeLeftOut.see)).toBeNull();
  expect(bar()).toBe(copy.submit);
  cleanup();
  answers.preview.mockImplementation(() => json(200, { ...PREVIEW, ...leftOutOf(2), readable_row_count: 0 }));
  await openColumns();
  expect(screen.queryByText(copy.willBeLeftOut.see)).toBeNull();
  expect(bar()).toContain(copy.nothingReadable.title);
});

test('QA 4: once the columns cannot be read, the rows left out of an earlier choice are not told of the next one', async () => {
  answers.preview.mockImplementation(() => json(200, { ...PREVIEW, ...leftOutOf(13) }));
  await openColumns();
  expect(bar()).toContain('13 linhas não vão ser importadas.');
  // The same column twice: nothing is read.
  await userEvent.selectOptions(select(copy.date), 'Descrição');
  const slow = held();
  answers.preview.mockReturnValueOnce(slow.answer);
  await userEvent.selectOptions(select(copy.date), 'Data valor');
  await waitFor(() => expect(answers.preview.mock.lastCall![0].mapping!.date_column).toBe('Data valor'));
  expect(bar()).not.toContain('linhas não vão');
  slow.arrive(json(200, { ...PREVIEW, ...leftOutOf(2) }));
  await waitFor(() => expect(bar()).toContain('2 linhas não vão ser importadas.'));
});

test('QA 5: the sheet that was read is named when there are others, and only then', async () => {
  answers.preview.mockImplementation(() => json(200, { ...PREVIEW, sheet: { name: 'Março', unread_count: 2 } }));
  await openColumns();
  const said = screen.getByText('O ficheiro tem mais 2 folhas com conteúdo, que não vão ser importadas.').closest('.message')!;
  expect(said.textContent).toContain('Só foi lida a folha «Março».');
  expect(within(said as HTMLElement).getByText('Março').tagName).toBe('BDI');
  expect(said.textContent).toContain(copy.sheets.wayOut.other);
  cleanup();
  answers.preview.mockImplementation(() => json(200, { ...PREVIEW, sheet: { name: 'Março', unread_count: 0 } }));
  await openColumns();
  expect(screen.queryByText(/^Só foi lida a folha/)).toBeNull();
});
