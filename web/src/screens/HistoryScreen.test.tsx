import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { afterEach, beforeAll, beforeEach, expect, test, vi } from 'vitest';
import type { Import } from '../api/client';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { HistoryScreen } from './HistoryScreen';

const copy = messages.history;

/** Stands for the API, faithful to contracts/openapi.yaml. */
let imports: Import[];
type Answer = Response | Promise<Response>;
const answers = {
  list: vi.fn<(limit: number, offset: number) => Answer>(),
  remove: vi.fn<(id: string) => Answer>(),
};
const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const problem = (status = 500, code = 'unexpected_error') => json(status, { type: 'about:blank', title: '', status, code });
const upload = (id: number, transactions: number, more: Partial<Import> = {}): Import => ({
  id: String(id),
  account_id: 'Conta',
  account_name: 'Conta à ordem',
  file_name: `extrato-${id}.csv`,
  // Written as where she is, whatever the time zone of the test.
  imported_at: new Date(2026, 2, 5, 9, 7).toISOString(),
  added_count: transactions,
  skipped_count: 0,
  rejected_count: 0,
  transaction_count: transactions,
  ...more,
});

beforeAll(() => {
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '');
  };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open');
  };
});
beforeEach(() => {
  imports = [
    upload(3, 1036, { file_name: '<b>março</b>.csv', skipped_count: 12, rejected_count: 2 }),
    upload(2, 1),
    upload(1, 0, { skipped_count: 7 }),
  ];
  answers.list.mockReset().mockImplementation((limit, offset) =>
    json(200, { items: imports.slice(offset, offset + limit), total_count: imports.length }),
  );
  answers.remove.mockReset().mockImplementation((id) => {
    const found = imports.find((one) => one.id === id);
    imports = imports.filter((one) => one !== found);
    return found ? json(200, { removed_transactions: found.transaction_count }) : problem(404, 'not_found');
  });
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    const { pathname, searchParams } = new URL(address, 'http://127.0.0.1');
    if (pathname === '/api/session') return new Response(null, { status: 204 });
    if (options.method === 'DELETE') return answers.remove(/^\/api\/imports\/(.+)$/.exec(pathname)![1]!);
    expect(pathname).toBe('/api/imports');
    return answers.list(Number(searchParams.get('limit')), Number(searchParams.get('offset')));
  });
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function open() {
  render(
    <MemoryRouter initialEntries={['/historico']}>
      <Shell>
        <HistoryScreen />
      </Shell>
    </MemoryRouter>,
  );
}
const rows = async () => {
  await waitFor(() => expect(screen.getByRole('table').getAttribute('aria-busy')).toBeNull());
  return within(screen.getByRole('table'))
    .getAllByRole('row')
    .slice(1)
    .map((row) => [...row.children].map(({ textContent }) => textContent));
};
const button = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>('button', { name });
const deletionOf = (file: string) => button(`Eliminar a importação do ficheiro «${file}», de 05/03/2026\u00a009:07`);
const heading = () => screen.getByRole('heading', { level: 2, name: copy.heading });
const notice = () => document.querySelector('.notice p')?.textContent;
const said = () => [...screen.getByRole('alertdialog').querySelectorAll('p')].map(({ textContent }) => textContent);

test('S-002/AC-10: each import with its moment, file, account and three numbers, the newest first', async () => {
  open();
  expect(await rows()).toEqual([
    ['05/03/2026\u00a009:07', '<b>março</b>.csv', 'Conta à ordem', '1\u00a0036', '12', '2', 'Eliminar'],
    ['05/03/2026\u00a009:07', 'extrato-2.csv', 'Conta à ordem', '1', '0', '0', 'Eliminar'],
    ['05/03/2026\u00a009:07', 'extrato-1.csv', 'Conta à ordem', '0', '7', '0', 'Eliminar'],
  ]);
  expect(screen.getByRole('heading', { level: 1, name: 'Histórico de importações' })).toBeDefined();
  expect(screen.getByText('3 importações')).toBeDefined();
});

test('no import yet: says so and offers the way to change that', async () => {
  imports = [];
  open();
  await screen.findByText('Ainda não importou nenhum ficheiro.');
  expect(screen.getByRole('link', { name: 'Importar ficheiro' }).getAttribute('href')).toBe('/importar');
  expect(screen.queryByRole('table')).toBeNull();
});

test('a reading that fails can be asked for again', async () => {
  answers.list.mockImplementationOnce(() => problem());
  open();
  await screen.findByRole('alert');
  await userEvent.click(button(messages.errors.retry));
  expect(await rows()).toHaveLength(3);
  expect(screen.queryByRole('alert')).toBeNull();
});

test.each([
  ['<b>março</b>.csv', 'Serão removidos 1\u00a0036 movimentos.', 'Importação eliminada. 1\u00a0036 movimentos removidos.'],
  ['extrato-2.csv', 'Será removido 1 movimento.', 'Importação eliminada. 1 movimento removido.'],
  ['extrato-1.csv', 'Não há movimentos para remover.', 'Importação eliminada. Não tinha movimentos.'],
])('S-008/AC-1, AC-3: %s: what will happen, nothing when she cancels, and what happened', async (file, before, after) => {
  open();
  await rows();
  await userEvent.click(deletionOf(file));
  expect(
    screen.getByRole('alertdialog', { name: `Eliminar a importação do ficheiro «${file}» na conta «Conta à ordem»?` }),
  ).toBeDefined();
  // Without movements nothing is lost, and nothing is said to be.
  expect(said()).toEqual(
    file === 'extrato-1.csv'
      ? [before]
      : [
          before,
          'As regras ficam. As categorias que escolheu à mão nesses movimentos perdem-se.',
          'Se outro ficheiro tiver os mesmos movimentos, importe-o outra vez para os recuperar.',
        ],
  );
  expect(document.activeElement).toBe(button('Cancelar'));
  await userEvent.keyboard('{Enter}');
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(answers.remove).not.toHaveBeenCalled();
  expect(await rows()).toHaveLength(3);

  await userEvent.click(deletionOf(file));
  await userEvent.click(button('Eliminar importação'));
  await waitFor(() => expect(notice()).toBe(after));
  expect(document.querySelector('.notice [role="status"]')).not.toBeNull();
  expect(document.activeElement).toBe(heading());
  expect((await rows()).map((row) => row[1])).not.toContain(file);
  expect(answers.list).toHaveBeenCalledTimes(2);
  await userEvent.click(button(messages.message.close));
  expect(notice()).toBeUndefined();
  await waitFor(() => expect(document.activeElement).toBe(heading()));
});

test('after a deletion the first Tab goes to the import that took its place', async () => {
  open();
  await rows();
  await userEvent.click(deletionOf('extrato-2.csv'));
  await userEvent.click(button('Eliminar importação'));
  await waitFor(() => expect(document.activeElement).toBe(heading()));
  await userEvent.tab();
  expect(document.activeElement).toBe(deletionOf('extrato-1.csv'));
});

test('the last row of the last page: the page before takes its place', async () => {
  imports = Array.from({ length: 51 }, (_, index) => upload(100 - index, 1));
  open();
  expect(await rows()).toHaveLength(50);
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 2');
  await waitFor(() => expect(document.activeElement).toBe(heading()));
  await userEvent.click(deletionOf('extrato-50.csv'));
  await userEvent.click(button('Eliminar importação'));
  await waitFor(async () => expect(await rows()).toHaveLength(50));
  expect(screen.queryByRole('navigation', { name: messages.pages.label })).toBeNull();
  expect(answers.list.mock.calls).toEqual([[50, 0], [50, 50], [50, 50], [50, 0]]);
});

test('the only import goes: the empty state, with the message above it', async () => {
  imports = [upload(1, 3)];
  open();
  await rows();
  await userEvent.click(deletionOf('extrato-1.csv'));
  await userEvent.click(button('Eliminar importação'));
  await screen.findByText(copy.empty);
  expect(notice()).toBe('Importação eliminada. 3 movimentos removidos.');
  expect(document.activeElement).toBe(heading());
});

test('an import already gone: said, and the table is read again', async () => {
  open();
  await rows();
  await userEvent.click(deletionOf('extrato-2.csv'));
  imports = imports.filter(({ id }) => id !== '2');
  await userEvent.click(button('Eliminar importação'));
  await waitFor(() => expect(notice()).toBe('Esta importação já não existe.'));
  await waitFor(async () => expect(await rows()).toHaveLength(2));
});

test('a deletion that fails keeps the dialog, says so, and can be tried again', async () => {
  answers.remove.mockImplementationOnce(() => problem());
  open();
  await rows();
  await userEvent.click(deletionOf('extrato-2.csv'));
  await userEvent.click(button('Eliminar importação'));
  expect((await screen.findByRole('alert')).textContent).toContain(copy.deletion.failed);
  await userEvent.click(button('Cancelar'));
  expect(await rows()).toHaveLength(3);
  // Opened again, it starts clean.
  await userEvent.click(deletionOf('extrato-2.csv'));
  expect(screen.queryByRole('alert')).toBeNull();
});

test('the question says how many movements there are now, and not how many were added', async () => {
  imports = [upload(1, 7, { added_count: 9 })];
  open();
  expect((await rows())[0]![3]).toBe('9');
  await userEvent.click(deletionOf('extrato-1.csv'));
  expect(said()[0]).toBe('Serão removidos 7 movimentos.');
});
