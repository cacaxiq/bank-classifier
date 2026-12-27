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
type Sent = { account: unknown; name: string; text: string; mapping: ColumnMapping | undefined };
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
const PREVIEW: ImportPreview = {
  file_kind: 'csv',
  header_row: 13,
  columns: ['Data lançamento', 'Data valor', 'Descrição', 'Montante', 'Saldo'],
  sample_rows: [
    ['05-03-2026', '06-03-2026', 'FARMÁCIA  SÃO JOÃO', '-1234.56', '10.00'],
    ['Saldo final', '', '', '', '10.00', 'a mais'],
  ],
  ignored_line_count: 11,
  layout_changed: false,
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
const stored = (added: number, rejected: ImportResult['rejected_rows'] = []): ImportResult => ({
  import: {
    id: '1',
    account_id: 'Conta',
    account_name: 'Conta',
    file_name: 'extrato.csv',
    imported_at: '2026-04-02T10:00:00Z',
    added_count: added,
    skipped_count: 0,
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
    };
    return address === '/api/imports' ? answers.store(sent) : answers.preview(sent);
  });
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function open() {
  render(
    <MemoryRouter initialEntries={['/importar']}>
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

async function openColumns(file = FILE) {
  open();
  await userEvent.upload(await fileField(), file);
  await userEvent.click(button(fileCopy.submit));
  await stepHeading(copy.heading);
}

test('S-001/AC-13: recognised columns are chosen, the reading is shown, and she imports at once', async () => {
  await openColumns();
  expect(answers.preview).toHaveBeenCalledExactlyOnceWith({
    account: 'Conta',
    name: 'extrato.csv',
    text: 'conteúdo',
    mapping: undefined,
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
    ['05/03/2026', 'FARMÁCIA SÃO JOÃO', 'Saída:-1\u00a0234,56\u00a0€'],
    ['Data ilegível: a linha 15 não vai ser importada.'],
  ]);

  await userEvent.click(button(copy.submit));
  expect(document.activeElement).toBe(await stepHeading(resultCopy.heading));
  expect(answers.store).toHaveBeenCalledExactlyOnceWith({
    account: 'Conta',
    name: 'extrato.csv',
    text: 'conteúdo',
    mapping: PROPOSED,
  });
  expect(screen.getByText('42 movimentos importados.')).toBeDefined();
  expect(screen.queryByRole('table')).toBeNull();
  expect(screen.queryByLabelText(fileCopy.field)).toBeNull();
  expect(screen.getByRole('link', { name: resultCopy.accounts }).getAttribute('href')).toBe('/');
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
  expect(answers.preview.mock.lastCall?.[0].mapping).toEqual(chosen);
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
  [413, 'file_too_large', problems.file_too_large],
  [422, 'file_not_readable', problems.file_not_readable],
  [404, 'not_found', messages.errors.unexpected],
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
  [422, 'file_type_not_accepted', problems.file_not_readable],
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
