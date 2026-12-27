import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createRef, type FormEvent } from 'react';
import { Link, MemoryRouter } from 'react-router';
import { afterEach, beforeAll, expect, test, vi } from 'vitest';
import { messages } from '../messages';
import { Amount } from './Amount';
import { Button, ButtonLink, IconButton } from './Button';
import { Category } from './Category';
import { ConfirmDialog } from './Dialog';
import { SelectField, TextField } from './Field';
import { Figures } from './Figures';
import { Message } from './Message';
import { navigation } from './navigation';
import { Page } from './Page';
import { EmptyState, Panel } from './Panel';
import { Shell } from './Shell';
import { Table, type Column } from './Table';

beforeAll(() => {
  // jsdom has no modal dialogs. The real focus behaviour is tested in the
  // browser by gallery/gallery.spec.ts.
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '');
  };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open');
  };
});
afterEach(cleanup);

test('a button acts once, and a busy one keeps the focus and does nothing', async () => {
  const act = vi.fn();
  const send = vi.fn((event: FormEvent) => event.preventDefault());
  const form = (busy: boolean) => (
    <form onSubmit={send}>
      <TextField label="Nome" />
      <Button type="submit" busy={busy} busyLabel="A criar…" onClick={act}>
        Criar
      </Button>
    </form>
  );
  const { rerender } = render(form(false));
  await userEvent.click(screen.getByRole('button', { name: 'Criar' }));
  expect(act).toHaveBeenCalledTimes(1);
  expect(send).toHaveBeenCalledTimes(1);

  rerender(form(true));
  const button = screen.getByRole('button', { name: 'A criar…' });
  expect(document.activeElement).toBe(button);
  expect(button.getAttribute('aria-disabled')).toBe('true');
  await userEvent.click(button);
  await userEvent.type(screen.getByLabelText('Nome'), 'x{Enter}');
  expect(act).toHaveBeenCalledTimes(1);
  expect(send).toHaveBeenCalledTimes(1);
});

test('a disabled button does nothing; an icon button has a name; a link goes to its screen', async () => {
  const act = vi.fn();
  render(
    <MemoryRouter>
      <Button disabled onClick={act}>
        Guardar
      </Button>
      <IconButton icon="close" label="Fechar" onClick={act} />
      <ButtonLink to="/importar">Importar</ButtonLink>
    </MemoryRouter>,
  );
  await userEvent.click(screen.getByRole('button', { name: 'Guardar' }));
  expect(act).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole('button', { name: 'Fechar' }));
  expect(act).toHaveBeenCalledTimes(1);
  expect(screen.getByRole('link', { name: 'Importar' }).getAttribute('href')).toBe('/importar');
});

test('a field is linked to its hint and to its error, and the error is announced', () => {
  const input = createRef<HTMLInputElement>();
  const { rerender } = render(<TextField ref={input} label="Nome" hint="por exemplo" />);
  const field = screen.getByRole('textbox', { name: 'Nome', description: 'por exemplo' });
  expect(input.current).toBe(field);
  expect(field.getAttribute('aria-invalid')).toBeNull();

  rerender(<TextField label="Nome" hint="por exemplo" error="Indique um nome." />);
  expect(
    screen
      .getByRole('textbox', { name: 'Nome', description: 'por exemplo Indique um nome.' })
      .getAttribute('aria-invalid'),
  ).toBe('true');
  expect(screen.getByRole('alert').textContent).toBe('Indique um nome.');
});

test('a select offers its options and shows its error the same way', async () => {
  render(
    <SelectField label="Coluna" error="Escolha outra.">
      <option>Data</option>
      <option>Montante</option>
    </SelectField>,
  );
  const field = screen.getByRole<HTMLSelectElement>('combobox', {
    name: 'Coluna',
    description: 'Escolha outra.',
  });
  await userEvent.selectOptions(field, 'Montante');
  expect(field.value).toBe('Montante');
});

test('a failure interrupts, other messages wait; the kind is said in words', async () => {
  const close = vi.fn();
  render(
    <>
      <Message kind="danger">Falhou.</Message>
      <Message kind="success" title="Regra criada." onClose={close} />
    </>,
  );
  expect(screen.getByRole('alert').textContent).toBe(`${messages.message.danger}Falhou.`);
  const status = screen.getByRole('status');
  expect(status.textContent).toContain(messages.message.success);
  await userEvent.click(within(status).getByRole('button', { name: messages.message.close }));
  expect(close).toHaveBeenCalledTimes(1);
});

test('the direction of an amount is written, not only coloured', () => {
  render(
    <>
      <p>
        <Amount text="20,00 €" direction="in" />
      </p>
      <p>
        <Amount text="-45,10 €" direction="out" />
      </p>
    </>,
  );
  const [first, second] = screen.getAllByRole('paragraph');
  expect(first!.textContent).toBe(`${messages.money.in}20,00 €`);
  expect(second!.textContent).toBe(`${messages.money.out}-45,10 €`);
});

test('each kind of category has its own mark', () => {
  const { container } = render(
    <>
      <Category name="Supermercado" kind="spending" />
      <Category name="Salário" kind="income" />
      <Category name="Entre contas" kind="internal_transfer" />
      <Category name="Por categorizar" kind="uncategorized" />
    </>,
  );
  const marks = [...container.querySelectorAll('path')].map(
    (path) => `${path.getAttribute('d')} ${path.getAttribute('stroke-dasharray')}`,
  );
  expect(new Set(marks).size).toBe(4);
  expect(screen.getByText('Salário')).toBeDefined();
});

test('every figure is named by its label', () => {
  render(
    <Figures
      figures={[
        { label: 'Saldo', value: '500,00 €', note: 'março de 2026', featured: true },
        { label: 'Receitas', value: '1 500,00 €', direction: 'in' },
      ]}
    />,
  );
  expect(screen.getAllByRole('term').map((term) => term.textContent)).toEqual(['Saldo', 'Receitas']);
  expect(screen.getAllByRole('definition').map((value) => value.textContent)).toEqual([
    '500,00 €',
    'março de 2026',
    '1 500,00 €',
  ]);
});

type Row = { id: number; name: string; total: string };
const COLUMNS: Column<Row>[] = [
  { key: 'name', header: 'Grupo', rowHeader: true, cell: ({ name }) => name },
  { key: 'total', header: 'Total', align: 'end', cell: ({ total }) => total },
];
const ROWS: Row[] = [{ id: 1, name: 'Café', total: '67,50 €' }];
const rowKey = ({ id }: Row) => id;

test('a table has a caption, column headers and a header in each row', () => {
  render(<Table caption="Grupos" columns={COLUMNS} rows={ROWS} rowKey={rowKey} />);
  const table = within(screen.getByRole('table', { name: 'Grupos' }));
  expect(table.getAllByRole('columnheader').map((cell) => cell.textContent)).toEqual(['Grupo', 'Total']);
  expect(table.getByRole('rowheader').textContent).toBe('Café');
  expect(table.getByRole('cell').textContent).toBe('67,50 €');
});

test('a table says when it is loading and when it has nothing', () => {
  const table = (loading: boolean, empty?: string) => (
    <Table caption="Grupos" columns={COLUMNS} rows={[]} rowKey={rowKey} loading={loading} empty={empty} />
  );
  const { rerender } = render(table(true));
  expect(screen.getByRole('table').getAttribute('aria-busy')).toBe('true');
  expect(screen.queryByText(messages.table.empty)).toBeNull();
  rerender(table(false));
  expect(screen.getByRole('cell').textContent).toBe(messages.table.empty);
  rerender(table(false, 'Sem grupos.'));
  expect(screen.getByRole('cell').textContent).toBe('Sem grupos.');
});

test('a table that scrolls sideways can be reached with the keyboard', async () => {
  render(<Table caption="Ficheiro" narrow="scroll" columns={COLUMNS} rows={ROWS} rowKey={rowKey} />);
  await userEvent.tab();
  expect(document.activeElement).toBe(screen.getByRole('region', { name: 'Ficheiro' }));
});

test('a confirmation says what happens, confirms, cancels and shows a failure', async () => {
  const confirm = vi.fn();
  const cancel = vi.fn();
  const dialog = (state: { busy?: boolean; error?: string }) => (
    <ConfirmDialog
      title="Eliminar?"
      confirmLabel="Eliminar importação"
      onConfirm={confirm}
      onCancel={cancel}
      {...state}
    >
      <p>42 movimentos.</p>
    </ConfirmDialog>
  );
  const { rerender } = render(dialog({}));
  expect(screen.getByRole('alertdialog', { name: 'Eliminar?', description: '42 movimentos.' })).toBeDefined();
  expect(document.activeElement).toBe(screen.getByRole('button', { name: messages.dialog.cancel }));
  await userEvent.click(screen.getByRole('button', { name: 'Eliminar importação' }));
  await userEvent.click(screen.getByRole('button', { name: messages.dialog.cancel }));
  expect(confirm).toHaveBeenCalledTimes(1);
  expect(cancel).toHaveBeenCalledTimes(1);

  // While it runs, neither button nor Escape does anything.
  rerender(dialog({ busy: true }));
  await userEvent.click(screen.getByRole('button', { name: 'Eliminar importação' }));
  const escape = new Event('cancel', { cancelable: true });
  screen.getByRole('alertdialog').dispatchEvent(escape);
  expect(escape.defaultPrevented).toBe(true);
  expect(confirm).toHaveBeenCalledTimes(1);
  expect(cancel).toHaveBeenCalledTimes(1);

  rerender(dialog({ error: messages.errors.unexpected }));
  expect(screen.getByRole('alert').textContent).toContain(messages.errors.unexpected);
});

test('a panel is named by its heading; an empty state offers the way out', () => {
  render(
    <Panel heading="Resumo" actions={<a href="/x">Ver</a>}>
      <EmptyState action={<Button>Importar</Button>}>Ainda não há movimentos.</EmptyState>
    </Panel>,
  );
  const panel = within(screen.getByRole('region', { name: 'Resumo' }));
  expect(panel.getByText('Ainda não há movimentos.')).toBeDefined();
  expect(panel.getByRole('button', { name: 'Importar' })).toBeDefined();
});

const LABELS = Object.values(messages.navigation.entries);

test('the navigation is in the agreed order', () => {
  expect(navigation.flatMap(({ entries }) => entries.map(({ label }) => label))).toEqual(LABELS);
});

test('an entry appears only when its screen exists', () => {
  const [daily, ...others] = navigation;
  const some = [
    { ...daily!, entries: daily!.entries.map((entry, index) => ({ ...entry, ready: index === 0 })) },
    ...others.map((group) => ({ ...group, entries: group.entries.map((e) => ({ ...e, ready: false })) })),
  ];
  const { rerender } = render(
    <MemoryRouter initialEntries={['/movimentos']}>
      <Shell navigation={some}>texto</Shell>
    </MemoryRouter>,
  );
  const nav = within(screen.getByRole('navigation', { name: messages.shell.navigation }));
  const links = nav.getAllByRole('link');
  expect(links.map((link) => link.textContent)).toEqual([messages.navigation.entries.transactions]);
  expect(links[0]!.getAttribute('aria-current')).toBe('page');
  expect(nav.getAllByRole('list')).toHaveLength(1);

  rerender(
    <MemoryRouter>
      <Shell navigation={some.slice(1)}>texto</Shell>
    </MemoryRouter>,
  );
  expect(screen.queryByRole('navigation')).toBeNull();
  expect(screen.queryByRole('button', { name: messages.shell.menu })).toBeNull();
});

test('the shell: skip link, menu, and the focus on the content of a new screen', async () => {
  const all = navigation.map((group) => ({
    ...group,
    entries: group.entries.map((entry) => ({ ...entry, ready: true })),
  }));
  render(
    <MemoryRouter>
      <Shell navigation={all}>
        <Page heading="Contas" lede="Resumo">
          <Link to="/regras">ir</Link>
        </Page>
      </Shell>
    </MemoryRouter>,
  );
  const main = screen.getByRole('main');
  expect(within(main).getByRole('heading', { level: 1, name: 'Contas' })).toBeDefined();
  expect(document.title).toBe(`Contas · ${messages.product.name}`);

  await userEvent.tab();
  expect(document.activeElement).toBe(screen.getByRole('link', { name: messages.shell.skip }));
  await userEvent.keyboard('{Enter}');
  expect(document.activeElement).toBe(main);
  expect(window.location.hash).toBe('');

  const menu = screen.getByRole('button', { name: messages.shell.menu });
  await userEvent.click(menu);
  expect(menu.getAttribute('aria-expanded')).toBe('true');
  await userEvent.click(screen.getByRole('link', { name: messages.navigation.entries.rules }));
  expect(menu.getAttribute('aria-expanded')).toBe('false');
  expect(document.activeElement).toBe(main);
});
