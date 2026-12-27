import { act, cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { afterEach, beforeAll, beforeEach, expect, test, vi } from 'vitest';
import type { Category, CategoryChange, CategoryInput, Rule } from '../api/client';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { CategoriesScreen } from './CategoriesScreen';

const copy = messages.categories;
type Answer = Response | Promise<Response>;

/** Stands for the API, faithful to contracts/openapi.yaml. */
let categories: Category[];
let rules: Rule[];
let addresses: string[];
const answers = {
  list: vi.fn<() => Answer>(),
  create: vi.fn<(input: CategoryInput) => Answer>(),
  change: vi.fn<(id: string, change: CategoryChange) => Answer>(),
  remove: vi.fn<(id: string, moveTo: string | null, rules: string | null) => Answer>(),
};
const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const problem = (status = 500, code = 'unexpected_error') => json(status, { type: 'about:blank', title: '', status, code });
const category = (name: string, kind: Category['kind'], transaction_count = 0, fixed_commitment = false): Category => ({
  id: name,
  name,
  kind,
  fixed_commitment,
  is_system: kind === 'uncategorized',
  transaction_count,
  rule_count: 0,
});
const rule = (text: string, of: string): Rule => ({
  id: text,
  text,
  direction: 'out',
  category_id: of,
  category_name: of,
  origin: 'own',
  sequence: 1,
  decided_count: 1,
});

beforeAll(() => {
  // jsdom has no modal dialogs, and does not give the focus back.
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '');
  };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open');
  };
});
beforeEach(() => {
  categories = [
    category('Habitação', 'spending', 12, true),
    category('Lazer', 'spending', 1036),
    category('Outras receitas', 'income', 1),
    category('Poupança', 'internal_transfer'),
    category('Por categorizar', 'uncategorized', 3),
    category('Salário', 'income', 2),
  ];
  rules = [rule('GINASIO', 'Lazer'), rule('<b>CINEMA</b>', 'Lazer'), rule('RENDA', 'Habitação')];
  addresses = [];
  answers.list.mockReset().mockImplementation(() =>
    json(200, [...categories].sort((one, other) => one.name.localeCompare(other.name, 'pt'))),
  );
  answers.create.mockReset().mockImplementation((input) => {
    const created = { ...category(input.name, input.kind), fixed_commitment: input.fixed_commitment };
    categories = [...categories, created];
    return json(201, created);
  });
  answers.change.mockReset().mockImplementation((id, change) => {
    const old = categories.find((one) => one.id === id)!;
    const kind = change.kind ?? old.kind;
    const changed = {
      ...old,
      ...change,
      fixed_commitment: kind === 'spending' && (change.fixed_commitment ?? old.fixed_commitment),
    };
    categories = categories.map((one) => (one === old ? changed : one));
    return json(200, changed);
  });
  answers.remove.mockReset().mockImplementation((id, moveTo, asked) => {
    const old = categories.find((one) => one.id === id)!;
    const own = rules.filter(({ category_id }) => category_id === id);
    const moves = asked !== 'delete' && moveTo !== 'Por categorizar';
    rules = rules.flatMap((one) =>
      one.category_id !== id ? [one] : moves ? [{ ...one, category_id: moveTo!, category_name: moveTo! }] : [],
    );
    categories = categories
      .filter((one) => one !== old)
      .map((one) => (one.id === moveTo ? { ...one, transaction_count: one.transaction_count + old.transaction_count } : one));
    return json(200, {
      moved_transactions: old.transaction_count,
      moved_rules: moves ? own.length : 0,
      deleted_rules: moves ? [] : own,
    });
  });
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    addresses.push(`${options.method ?? 'GET'} ${decodeURIComponent(address)}`);
    const { pathname, searchParams } = new URL(address, 'http://127.0.0.1');
    const [, , resource, id] = pathname.split('/').map(decodeURIComponent);
    const body = () => JSON.parse(String(options.body)) as never;
    switch (`${options.method ?? 'GET'} ${resource}`) {
      case 'GET session':
        return new Response(null, { status: 204 });
      case 'GET categories':
        return answers.list();
      case 'GET rules': {
        const items = rules.filter(({ category_id }) => category_id === searchParams.get('category_id'));
        return json(200, { items, total_count: items.length });
      }
      case 'POST categories':
        return answers.create(body());
      case 'PATCH categories':
        return answers.change(id!, body());
      case 'DELETE categories':
        return answers.remove(id!, searchParams.get('move_to'), searchParams.get('rules'));
      default:
        throw new Error(`Not expected: ${address}`);
    }
  });
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

async function open() {
  render(
    <MemoryRouter initialEntries={['/categorias']}>
      <Shell>
        <CategoriesScreen />
      </Shell>
    </MemoryRouter>,
  );
  await screen.findByRole('table', { name: 'Por categorizar' });
}
const table = (name: string) => within(screen.getByRole('table', { name }));
/** Name, kind, mark if any, and number, of each row. */
const rows = (name: string) =>
  table(name)
    .getAllByRole('row')
    .slice(1)
    .map((row) => [...row.children].slice(0, -1).map(({ textContent }) => textContent));
const names = (name: string) => rows(name).map(([first]) => first);
const button = (name: string) => screen.getByRole<HTMLButtonElement>('button', { name });
const mark = (name: string) => screen.getByRole<HTMLInputElement>('checkbox', { name: `Compromisso fixo de «${name}»` });
const notice = () => [...document.querySelectorAll('.notice p')].map(({ textContent }) => textContent);
const status = () => within(screen.getByRole('dialog')).getByRole('status').textContent;
const press = (name: string) => userEvent.click(button(name));
const openDeletion = async (name: string) => {
  await press(`Eliminar a categoria «${name}»`);
  await waitFor(() => expect(button(copy.deletion.submit).getAttribute('aria-disabled')).toBeNull());
  return screen.getByRole('alertdialog', { name: `Eliminar a categoria «${name}»?` });
};

test('S-004/AC-1: every category in the table of its kind, with its kind, its mark and its movements', async () => {
  await open();
  expect(rows('Despesas')).toEqual([
    ['Habitação', 'Despesa', 'Compromisso fixo de «Habitação»', '12 movimentos de «Habitação»'],
    ['Lazer', 'Despesa', 'Compromisso fixo de «Lazer»', '1\u00a0036 movimentos de «Lazer»'],
  ]);
  expect(mark('Habitação').checked).toBe(true);
  expect(mark('Lazer').checked).toBe(false);
  expect(names('Receitas')).toEqual(['Outras receitas', 'Salário']);
  expect(rows('Transferências internas')).toEqual([['Poupança', 'Transferência interna', '0 movimentos']]);
  // Only what is spending can be marked.
  expect(screen.getAllByRole('checkbox')).toHaveLength(2);
  expect(screen.getByRole('link', { name: '12 movimentos de «Habitação»' }).getAttribute('href')).toBe(
    '/movimentos?category_id=Habita%C3%A7%C3%A3o',
  );
});

test('S-004/AC-6: "Por categorizar" can only be renamed, and says why', async () => {
  await open();
  expect(rows('Por categorizar')[0]![1]).toBe(
    'Por categorizar (conta como receita ou despesa conforme o sinal)' +
      'Esta categoria não pode ser eliminada nem mudar de tipo, porque recebe os movimentos que nenhuma regra reconhece.',
  );
  expect(table('Por categorizar').getAllByRole('button').map((one) => one.getAttribute('aria-label'))).toEqual([
    'Mudar o nome da categoria «Por categorizar»',
  ]);
});

test('S-004/AC-2: a new category: its name is checked, a taken one is refused, and it says where to use it', async () => {
  await open();
  await press('Nova categoria');
  const field = () => screen.getByRole<HTMLInputElement>('textbox', { name: 'Nome da categoria' });
  expect(document.activeElement).toBe(field());
  const refused = async (written: string, reason: string) => {
    await userEvent.clear(field());
    // At once: a long name key by key is slow when the machine is busy.
    await userEvent.click(field());
    await userEvent.paste(written);
    await press('Criar categoria');
    expect((await screen.findByRole('alert')).textContent).toBe(reason);
    expect(document.activeElement).toBe(field());
  };
  await refused('   ', 'Indique um nome para a categoria.');
  await refused('x'.repeat(61), 'O nome da categoria pode ter até 60 caracteres.');
  expect(answers.create).not.toHaveBeenCalled();
  answers.create.mockImplementationOnce(() => problem(409, 'name_taken'));
  await refused('lazér', 'Já existe uma categoria com esse nome.');
  answers.create.mockImplementationOnce(() => problem());
  await press('Criar categoria');
  await waitFor(() => expect(screen.getByRole('alert').textContent).toContain(copy.form.failed));
  await userEvent.clear(field());
  await userEvent.type(field(), ' Animais ');
  await userEvent.click(screen.getByRole('checkbox', { name: 'Compromisso fixo' }));
  await press('Criar categoria');
  await waitFor(() =>
    expect(notice()).toEqual(['Categoria «Animais» criada.', 'Já a pode escolher em Movimentos e em Regras. Continuar com os movimentos por categorizar']),
  );
  expect(answers.create).toHaveBeenLastCalledWith({ name: 'Animais', kind: 'spending', fixed_commitment: true });
  expect(names('Despesas')).toEqual(['Animais', 'Habitação', 'Lazer']);
});

test('S-004/AC-4: the mark is not offered, nor sent, for a new category that is not spending', async () => {
  await open();
  await press('Nova categoria');
  await userEvent.type(screen.getByRole('textbox'), 'Rendas');
  await userEvent.click(screen.getByRole('checkbox', { name: 'Compromisso fixo' }));
  await userEvent.click(screen.getByRole('radio', { name: 'Receita' }));
  expect(screen.queryByRole('checkbox', { name: 'Compromisso fixo' })).toBeNull();
  await press('Criar categoria');
  await waitFor(() => expect(names('Receitas')).toContain('Rendas'));
  expect(answers.create).toHaveBeenCalledExactlyOnceWith({ name: 'Rendas', kind: 'income', fixed_commitment: false });
});

test('S-004/AC-3: a name is written in its row; Escape gives up, a taken one is refused, the focus stays there', async () => {
  await open();
  const opener = 'Mudar o nome da categoria «Lazer»';
  const field = () => screen.getByRole<HTMLInputElement>('textbox', { name: 'Nome da categoria' });
  await press(opener);
  expect(document.activeElement).toBe(field());
  await userEvent.keyboard('Outro{Escape}');
  expect(screen.queryByRole('textbox')).toBeNull();
  expect(document.activeElement).toBe(button(opener));
  // The same name asks for nothing.
  await press(opener);
  await userEvent.keyboard('{Enter}');
  expect(screen.queryByRole('textbox')).toBeNull();
  expect(answers.change).not.toHaveBeenCalled();

  await press(opener);
  await userEvent.clear(field());
  await userEvent.keyboard('{Enter}');
  expect(screen.getByRole('alert').textContent).toBe('Indique um nome para a categoria.');
  for (const [failure, said] of [
    [problem(409, 'name_taken'), 'Já existe uma categoria com esse nome.'],
    [problem(), 'Não foi possível mudar o nome. Tente de novo.'],
  ] as const) {
    answers.change.mockImplementationOnce(() => failure);
    await userEvent.type(field(), 'a');
    await userEvent.click(button('Guardar'));
    await waitFor(() => expect(screen.getByRole('alert').textContent).toBe(said));
    expect(document.activeElement).toBe(field());
  }
  await userEvent.clear(field());
  await userEvent.keyboard('Cultura{Enter}');
  await waitFor(() => expect(notice()).toEqual(['A categoria «Lazer» chama-se agora «Cultura».']));
  expect(answers.change).toHaveBeenLastCalledWith('Lazer', { name: 'Cultura' });
  expect(names('Despesas')).toEqual(['Cultura', 'Habitação']);
  await waitFor(() => expect(document.activeElement).toBe(button('Mudar o nome da categoria «Cultura»')));
});

test('S-004/AC-4: the mark is saved when pressed, once, and goes back when it is not saved', async () => {
  await open();
  let arrive!: () => void;
  const saved = answers.change.getMockImplementation()!;
  answers.change.mockImplementationOnce(
    (id, change) => new Promise((resolve) => (arrive = () => resolve(saved(id, change) as Response))),
  );
  await userEvent.click(mark('Lazer'));
  expect(mark('Lazer').checked).toBe(true);
  await userEvent.click(mark('Lazer'));
  expect(answers.change).toHaveBeenCalledExactlyOnceWith('Lazer', { fixed_commitment: true });
  await act(async () => arrive());
  expect(mark('Lazer').checked).toBe(true);
  expect(screen.getByText('«Lazer» é agora um compromisso fixo.')).toBeDefined();
  expect(document.activeElement).toBe(mark('Lazer'));

  answers.change.mockImplementationOnce(() => problem());
  await userEvent.click(mark('Lazer'));
  await waitFor(() => expect(notice()).toEqual(['Não foi possível guardar o compromisso fixo de «Lazer». Tente de novo.']));
  expect(mark('Lazer').checked).toBe(true);
  await userEvent.click(mark('Lazer'));
  await waitFor(() => expect(notice()).toEqual([]));
  expect(mark('Lazer').checked).toBe(false);
});

test('S-004/AC-11: another kind: chosen first, then what it changes, and only then sent', async () => {
  await open();
  // An import in another window, since the list was read.
  categories = categories.map((one) => (one.id === 'Habitação' ? { ...one, transaction_count: 13 } : one));
  await press('Mudar o tipo da categoria «Habitação»');
  expect(screen.getAllByRole<HTMLInputElement>('radio').map(({ value, checked }) => [value, checked])).toEqual([
    ['income', false],
    ['internal_transfer', false],
  ]);
  expect(status()).toBe('Escolha o novo tipo para ver o que muda.');
  await press('Mudar tipo');
  expect(answers.change).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole('radio', { name: 'Transferência interna' }));
  expect(
    screen.getByRole('dialog', { name: 'Mudar o tipo da categoria «Habitação» de Despesa para Transferência interna?' }),
  ).toBeDefined();
  await waitFor(() =>
    expect(status()).toBe(
      '13 movimentos passam a contar de forma diferente nos totais e relatórios.' +
        'A marca «Compromisso fixo» será removida.' +
        'Os movimentos e as regras ficam nesta categoria.',
    ),
  );
  await press('Cancelar');
  expect(answers.change).not.toHaveBeenCalled();
  expect(names('Despesas')).toContain('Habitação');

  await press('Mudar o tipo da categoria «Habitação»');
  await userEvent.click(screen.getByRole('radio', { name: 'Transferência interna' }));
  answers.change.mockImplementationOnce(() => problem());
  await waitFor(() => expect(status()).toContain('13 movimentos'));
  await press('Mudar tipo');
  expect((await screen.findByRole('alert')).textContent).toContain(copy.kindChange.failed);
  await press('Mudar tipo');
  await waitFor(() =>
    expect(notice()).toEqual(['Tipo alterado.', 'A categoria «Habitação» está agora em «Transferências internas».']),
  );
  expect(answers.change).toHaveBeenLastCalledWith('Habitação', { kind: 'internal_transfer' });
  expect(names('Despesas')).toEqual(['Lazer']);
  expect(names('Transferências internas')).toEqual(['Habitação', 'Poupança']);
  // She follows it to its new table.
  await waitFor(() => expect(document.activeElement).toBe(button('Mudar o tipo da categoria «Habitação»')));
});

test.each([
  ['Outras receitas', 'Despesa', '1 movimento passa a contar de forma diferente nos totais e relatórios.'],
  ['Poupança', 'Receita', 'Não tem movimentos: os totais e os relatórios ficam iguais.'],
])('S-004/AC-11: the number of «%s», without a word about a mark it does not have', async (name, kind, said) => {
  await open();
  await press(`Mudar o tipo da categoria «${name}»`);
  await userEvent.click(screen.getByRole('radio', { name: kind }));
  await waitFor(() => expect(status()).toBe(`${said}Os movimentos e as regras ficam nesta categoria.`));
});

test('S-004/AC-5: deleting says how many movements and which rules, and where they go; cancelling changes nothing', async () => {
  await open();
  const question = await openDeletion('Lazer');
  expect(within(question).getAllByRole('status')[0]!.textContent).toBe(
    'Serão movidos 1\u00a0036 movimentos e eliminadas 2 regras da categoria «Lazer».',
  );
  expect(document.activeElement).toBe(button('Cancelar'));
  const receiver = within(question).getByRole<HTMLSelectElement>('combobox', { name: 'Mover os movimentos para' });
  expect(receiver.selectedOptions[0]!.text).toBe('Por categorizar');
  expect([...receiver.options].map(({ text }) => text)).not.toContain('Lazer');
  // From a person: shown as text.
  expect(within(question).getAllByRole('listitem').map(({ textContent }) => textContent)).toEqual([
    '«GINASIO» → Lazer',
    '«<b>CINEMA</b>» → Lazer',
  ]);
  expect(question.textContent).toContain('também os que escolheu à mão');
  await press('Cancelar');
  expect(answers.remove).not.toHaveBeenCalled();
  expect(names('Despesas')).toContain('Lazer');

  await openDeletion('Lazer');
  await userEvent.selectOptions(screen.getByRole('combobox'), 'Salário');
  expect(screen.getByRole('alertdialog').textContent).toContain('Passam a contar como receita nos totais e relatórios.');
  // The rules go too, unless she says otherwise.
  expect(within(screen.getByRole('alertdialog')).getAllByRole('status')[0]!.textContent).toBe(
    'Serão movidos 1\u00a0036 movimentos e 2 regras da categoria «Lazer».',
  );
  const choice = screen.getByRole('group', { name: 'O que acontece às regras' });
  expect(within(choice).getByRole<HTMLInputElement>('radio', { name: 'Passam para «Salário»' }).checked).toBe(true);
  expect([...screen.getByRole('list', { name: 'Regras que passam para «Salário»' }).children].map(({ textContent }) => textContent)).toEqual([
    '«GINASIO» → Salário',
    '«<b>CINEMA</b>» → Salário',
  ]);
  expect(screen.getByText('Continuam a categorizar os próximos movimentos, agora em «Salário».')).toBeDefined();
  expect(screen.queryByText(/Para manter alguma/)).toBeNull();
  answers.remove.mockImplementationOnce(() => problem());
  await press('Eliminar categoria');
  expect((await screen.findByRole('alert')).textContent).toContain(copy.deletion.failed);
  await press('Eliminar categoria');
  await waitFor(() =>
    expect(notice()).toEqual([
      'Categoria eliminada. 1\u00a0036 movimentos movidos, 2 regras movidas.',
      'Os movimentos e as regras de «Lazer» estão agora em «Salário». Ver os movimentos de «Salário»',
    ]),
  );
  expect(answers.remove).toHaveBeenLastCalledWith('Lazer', 'Salário', 'move');
  expect(names('Despesas')).toEqual(['Habitação']);
  expect(rows('Receitas')[1]![2]).toContain('1\u00a0038');
  // On the heading of its table; then the row that is left.
  expect(document.activeElement).toBe(screen.getByRole('heading', { level: 2, name: 'Despesas' }));
  await userEvent.tab();
  expect(document.activeElement).toBe(button('Mudar o nome da categoria «Habitação»'));
  // No name in any address.
  expect(addresses.filter((address) => address.includes('CINEMA'))).toEqual([]);
});

test.each([
  ['Outras receitas', 'Será movido 1 movimento da categoria «Outras receitas». Não tem regras.', 'Categoria eliminada. 1 movimento movido, nenhuma regra eliminada.'],
  ['Poupança', 'A categoria «Poupança» não tem movimentos nem regras.', 'Categoria eliminada. Não tinha movimentos nem regras.'],
  ['Só regras', 'Será eliminada 1 regra da categoria «Só regras». Não tem movimentos.', 'Categoria eliminada. Nenhum movimento movido, 1 regra eliminada.'],
  ['Uma e uma', 'Será movido 1 movimento e eliminada 1 regra da categoria «Uma e uma».', 'Categoria eliminada. 1 movimento movido, 1 regra eliminada.'],
])('S-004/AC-5: what goes with «%s», said as it is', async (name, before, after) => {
  categories = [...categories, category('Só regras', 'spending'), category('Uma e uma', 'spending', 1)];
  rules = [...rules, rule('SO', 'Só regras'), rule('UMA', 'Uma e uma')];
  await open();
  const question = await openDeletion(name);
  expect(within(question).getAllByRole('status')[0]!.textContent).toBe(before);
  // Nothing to move: nowhere to choose.
  expect(within(question).queryAllByRole('combobox')).toHaveLength(name === 'Poupança' ? 0 : 1);
  await press('Eliminar categoria');
  await waitFor(() => expect(notice()[0]).toBe(after));
});

test('S-004/AC-5: the rules can be deleted instead; into «Por categorizar» there is no choice', async () => {
  await open();
  await openDeletion('Lazer');
  const choice = () => screen.queryByRole('group', { name: 'O que acontece às regras' });
  expect(choice()).toBeNull();
  await userEvent.selectOptions(screen.getByRole('combobox'), 'Habitação');
  await userEvent.click(within(choice()!).getByRole('radio', { name: 'São eliminadas' }));
  expect(within(screen.getByRole('alertdialog')).getAllByRole('status')[0]!.textContent).toBe(
    'Serão movidos 1\u00a0036 movimentos e eliminadas 2 regras da categoria «Lazer».',
  );
  expect(screen.getByRole('list', { name: 'Regras que são eliminadas' }).children).toHaveLength(2);
  await press('Eliminar categoria');
  await waitFor(() => expect(notice()[0]).toBe('Categoria eliminada. 1\u00a0036 movimentos movidos, 2 regras eliminadas.'));
  expect(answers.remove).toHaveBeenLastCalledWith('Lazer', 'Habitação', 'delete');
});

test('S-004/AC-5: a category with rules only can be joined with another too', async () => {
  categories = [...categories, category('Só regras', 'spending')];
  rules = [...rules, rule('SO', 'Só regras')];
  await open();
  await openDeletion('Só regras');
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Passar as regras para' }), 'Habitação');
  expect(within(screen.getByRole('alertdialog')).getAllByRole('status')[0]!.textContent).toBe(
    'Será movida 1 regra da categoria «Só regras». Não tem movimentos.',
  );
  expect(screen.getByRole('radio', { name: 'Passa para «Habitação»' })).toBeDefined();
  await press('Eliminar categoria');
  await waitFor(() =>
    expect(notice()).toEqual([
      'Categoria eliminada. Nenhum movimento movido, 1 regra movida.',
      'As regras de «Só regras» estão agora em «Habitação».',
    ]),
  );
});

test('QA 5: the category of the card payments: the same money would count twice, and it is said before', async () => {
  const twice = /as compras do cartão e o pagamento da fatura passam a contar os dois/;
  const silent = /deixa também de avisar quando faltam as compras/;
  categories = [...categories, category('Entre contas', 'internal_transfer')].map((one) =>
    one.id === 'Poupança' ? { ...one, transaction_count: 4 } : one,
  );
  rules = [...rules, rule('MESADA', 'Poupança')];
  await open();
  await openDeletion('Poupança');
  expect(screen.queryByText(twice)).toBeNull();
  await press('Cancelar');
  rules = [...rules, { ...rule('PAGAMENTO CARTAO', 'Poupança'), origin: 'starting' }];
  await openDeletion('Poupança');
  const choose = (name: string) => userEvent.selectOptions(screen.getByRole('combobox'), name);
  for (const name of ['Por categorizar', 'Habitação']) {
    await choose(name);
    expect(screen.getByText(twice).textContent).toBe(
      'Se é aqui que estão os pagamentos do cartão, as compras do cartão e o pagamento da fatura passam a contar os dois como despesa: o mesmo dinheiro conta duas vezes.',
    );
    expect(screen.getByText(silent)).toBeDefined();
  }
  // Where it goes on not counting, nothing changes while its rules go too.
  await choose('Entre contas');
  expect(screen.queryByText(twice)).toBeNull();
  expect(screen.queryByText(silent)).toBeNull();
  await userEvent.click(screen.getByRole('radio', { name: 'São eliminadas' }));
  expect(screen.getByText(silent)).toBeDefined();
});

test('QA 5: that it is final is read right after what goes', async () => {
  await open();
  await openDeletion('Lazer');
  const [first, second] = [...screen.getByRole('alertdialog').querySelectorAll('p')].slice(0, 2);
  expect(first!.className).toBe('consequence');
  expect(second!.textContent).toBe(copy.deletion.final);
});

test('many rules are read in a frame that the keyboard reaches', async () => {
  rules = Array.from({ length: 12 }, (_, index) => rule(`LOJA ${index}`, 'Lazer'));
  await open();
  await openDeletion('Lazer');
  const frame = screen.getByRole('region', { name: 'Regras que são eliminadas' });
  expect(frame.tabIndex).toBe(0);
  expect(within(frame).getAllByRole('listitem')).toHaveLength(12);
});

test('the receiving category was deleted in another window: said beside it, and nothing went', async () => {
  await open();
  await openDeletion('Lazer');
  await userEvent.selectOptions(screen.getByRole('combobox'), 'Salário');
  categories = categories.filter(({ id }) => id !== 'Salário');
  answers.remove.mockImplementationOnce(() => problem(422, 'validation_failed'));
  await press('Eliminar categoria');
  expect((await screen.findByRole('alert')).textContent).toBe('Essa categoria já não existe. Escolha outra.');
  const receiver = screen.getByRole<HTMLSelectElement>('combobox');
  expect(receiver.selectedOptions[0]!.text).toBe('Por categorizar');
  await waitFor(() => expect([...receiver.options].map(({ text }) => text)).not.toContain('Salário'));
});

test('numbers that do not come: nothing can be confirmed, and they can be asked for again', async () => {
  await open();
  answers.list.mockImplementationOnce(() => problem());
  await press('Eliminar a categoria «Lazer»');
  await screen.findByText(copy.deletion.notCounted);
  await press('Eliminar categoria');
  expect(answers.remove).not.toHaveBeenCalled();
  await press(messages.errors.retry);
  await screen.findByRole('combobox');
  await press('Cancelar');

  answers.list.mockImplementationOnce(() => problem());
  await press('Mudar o tipo da categoria «Lazer»');
  await userEvent.click(screen.getByRole('radio', { name: 'Receita' }));
  await screen.findByText(copy.kindChange.notCounted);
  await press('Mudar tipo');
  expect(answers.change).not.toHaveBeenCalled();
  await press(messages.errors.retry);
  await waitFor(() => expect(status()).toContain('1\u00a0036 movimentos'));
});

test.each([
  ['its question opens', async () => press('Eliminar a categoria «Lazer»')],
  ['its mark is pressed', async () => userEvent.click(mark('Lazer'))],
  [
    'its name is saved',
    async () => {
      await press('Mudar o nome da categoria «Lazer»');
      await userEvent.keyboard('Cultura{Enter}');
    },
  ],
])('a category already gone when %s: said, and it leaves the list', async (_when, act) => {
  await open();
  categories = categories.filter(({ id }) => id !== 'Lazer');
  answers.change.mockImplementation(() => problem(404, 'not_found'));
  await act();
  await waitFor(() => expect(notice()).toEqual(['Esta categoria já não existe.']));
  expect(names('Despesas')).toEqual(['Habitação']);
  expect(screen.queryByRole('alertdialog')).toBeNull();
  // The focus moves a moment after the message is drawn.
  await waitFor(() =>
    expect(document.activeElement).toBe(screen.getByRole('heading', { level: 2, name: 'Despesas' })),
  );
});

test('what could not be read is asked for again with one button', async () => {
  answers.list.mockImplementationOnce(() => problem());
  render(
    <MemoryRouter>
      <Shell>
        <CategoriesScreen />
      </Shell>
    </MemoryRouter>,
  );
  await screen.findByRole('alert');
  expect(screen.queryByRole('table')).toBeNull();
  await press(messages.errors.retry);
  await screen.findByRole('table', { name: 'Receitas' });
});
