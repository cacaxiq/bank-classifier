import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { HomeScreen } from './HomeScreen';
import { SettingsScreen } from './SettingsScreen';

const { location, deletion } = messages.settings;
const FOLDER = '/Users/alguém <b>inventado</b>/bank-classifier';

/** Stands for the API, faithful to contracts/openapi.yaml. */
const answers = { storage: vi.fn<() => Response>(), remove: vi.fn<(body: unknown) => Response | Promise<Response>>() };
const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const failure = () => json(500, { type: 'about:blank', title: '', status: 500, code: 'unexpected_error' });

beforeEach(() => {
  answers.storage.mockReset().mockImplementation(() => json(200, { location: FOLDER, folder_readable_by_others: false }));
  answers.remove.mockReset().mockImplementation(() => new Response(null, { status: 204 }));
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    switch (`${options.method ?? 'GET'} ${address}`) {
      case 'GET /api/session':
        return new Response(null, { status: 204 });
      case 'GET /api/settings/storage':
        return answers.storage();
      case 'POST /api/data/deletion':
        return answers.remove(JSON.parse(String(options.body)));
      default:
        return json(200, []);
    }
  });
  render(
    <MemoryRouter initialEntries={['/definicoes']}>
      <Shell>
        <Routes>
          <Route path="/definicoes" element={<SettingsScreen />} />
          <Route path="*" element={<HomeScreen />} />
        </Routes>
      </Shell>
    </MemoryRouter>,
  );
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const word = () => screen.getByRole<HTMLInputElement>('textbox', { name: 'Para confirmar, escreva ELIMINAR' });
const button = () => screen.getByRole<HTMLButtonElement>('button', { name: deletion.submit });

test('S-008/AC-7: where the data is, how to copy it, and no warning when nobody else reads the folder', async () => {
  const panel = within(screen.getByRole('region', { name: 'Onde estão os seus dados' }));
  expect((await panel.findByText(FOLDER)).tagName).toBe('BDI');
  expect(panel.getByText(location.backup)).toBeDefined();
  expect(panel.getByText(location.noSync)).toBeDefined();
  expect(screen.queryByText(location.readable)).toBeNull();
});

test('a folder that others can read is told; one that cannot be read can be asked for again', async () => {
  await screen.findByText(FOLDER);
  cleanup();
  answers.storage.mockImplementationOnce(failure);
  answers.storage.mockImplementation(() => json(200, { location: FOLDER, folder_readable_by_others: true }));
  render(
    <MemoryRouter>
      <SettingsScreen />
    </MemoryRouter>,
  );
  await userEvent.click(await screen.findByRole('button', { name: messages.errors.retry }));
  expect((await screen.findByText(location.readable)).closest('.message')!.className).toContain('warning');
  expect(screen.queryByRole('alert')).toBeNull();
});

test('S-008/AC-4: what goes and what stays, a copy first, and nothing before the exact word', async () => {
  const lists = screen.getAllByRole('list').filter((list) => list.closest('.things'));
  expect(lists.map((list) => [...list.children].map(({ textContent }) => textContent))).toEqual([
    [...deletion.going],
    [...deletion.staying],
  ]);
  expect(screen.getByText(deletion.copyFirst)).toBeDefined();
  expect(button().disabled).toBe(true);
  for (const typed of ['eliminar', 'ELIMINA', ' ELIMINAR', 'ELIMINAR ', 'ELIMINARR']) {
    await userEvent.clear(word());
    await userEvent.type(word(), typed);
    expect(button().disabled).toBe(true);
  }
  expect(screen.queryByText(deletion.ready)).toBeNull();
  await userEvent.clear(word());
  await userEvent.type(word(), 'ELIMINAR');
  expect(button().disabled).toBe(false);
  expect(screen.getByText(deletion.ready).getAttribute('role')).toBe('status');
  // Enter in the field is not the button.
  await userEvent.type(word(), '{Enter}');
  await userEvent.type(word(), '{Backspace}');
  expect(button().disabled).toBe(true);
  expect(answers.remove).not.toHaveBeenCalled();
});

const OTHER_PAGES =
  'Se tiver outras páginas do programa abertas, feche-as: podem ainda mostrar o que foi eliminado.';

test('S-008/AC-5, SP-021/TC-7: afterwards it is the first run, which says that everything was deleted and asks to close other pages', async () => {
  await userEvent.type(word(), 'ELIMINAR');
  await userEvent.click(button());
  await screen.findByRole('heading', { level: 1, name: messages.firstRun.title });
  expect(answers.remove).toHaveBeenCalledExactlyOnceWith({ confirmed: true });
  expect(screen.getByText('Todos os dados foram eliminados.')).toBeDefined();
  expect(screen.getByText(OTHER_PAGES).closest('[role="status"]')!.textContent).toContain('Todos os dados');
  expect(document.activeElement).toBe(screen.getByRole('main'));
  await userEvent.click(screen.getByRole('button', { name: messages.message.close }));
  expect(screen.queryByText('Todos os dados foram eliminados.')).toBeNull();
  expect(screen.queryByText(OTHER_PAGES)).toBeNull();
});

test('while it deletes a second press does nothing; a failure is said there, with the word kept', async () => {
  let answer: (response: Response) => void = () => {};
  answers.remove.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)));
  await userEvent.type(word(), 'ELIMINAR');
  await userEvent.click(button());
  const busy = screen.getByRole('button', { name: deletion.submitting });
  await userEvent.click(busy);
  expect(word().readOnly).toBe(true);
  answer(failure());
  await waitFor(() => expect(screen.getByRole('alert').textContent).toContain(deletion.failed));
  expect(answers.remove).toHaveBeenCalledTimes(1);
  expect(word().value).toBe('ELIMINAR');
  expect(button().disabled).toBe(false);
});

test('gone to another screen before the end: she is taken to the start, which has nothing of before', async () => {
  let answer: (response: Response) => void = () => {};
  answers.remove.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)));
  await userEvent.type(word(), 'ELIMINAR');
  await userEvent.click(button());
  await userEvent.click(screen.getByRole('link', { name: messages.product.name }));
  await screen.findByRole('heading', { level: 1, name: messages.firstRun.title });
  expect(screen.queryByText(deletion.done)).toBeNull();
  answer(new Response(null, { status: 204 }));
  await screen.findByText(deletion.done);
});
