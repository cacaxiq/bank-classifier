import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { afterEach, beforeAll, beforeEach, expect, test, vi } from 'vitest';
import type { Category, HeldBack, Rule, RuleOutcome } from '../api/client';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { RulesScreen } from './RulesScreen';

const copy = messages.rules;

/** Stands for the API, faithful to contracts/openapi.yaml. */
let rules: Rule[];
type Answer = Response | Promise<Response>;
const answers = {
  list: vi.fn<(limit: number, offset: number) => Answer>(),
  categories: vi.fn<() => Answer>(),
  preview: vi.fn<(body: unknown) => Answer>(),
  create: vi.fn<(body: unknown) => Answer>(),
  change: vi.fn<(id: string, body: unknown) => Answer>(),
  remove: vi.fn<(id: string) => Answer>(),
};
/** Every address asked for, to prove that no text is in one. */
let addresses: string[];

const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const problem = (status = 500, code = 'unexpected_error') => json(status, { type: 'about:blank', title: '', status, code });
const CATEGORIES: Category[] = (
  [
    ['Supermercado', 'spending'],
    ['Saúde', 'spending'],
    ['Salário', 'income'],
    ['Por categorizar', 'uncategorized'],
  ] as const
).map(([name, kind]) => ({
  id: name,
  name,
  kind,
  fixed_commitment: false,
  is_system: kind === 'uncategorized',
  transaction_count: 0,
  rule_count: 0,
}));
const rule = (sequence: number, text: string, category: string, more: Partial<Rule> = {}): Rule => ({
  id: `r${sequence}`,
  text,
  direction: 'out',
  category_id: category,
  category_name: category,
  origin: 'starting',
  sequence,
  decided_count: sequence,
  ...more,
});
const outcome = (saved: Rule, changed_count: number, held_back: HeldBack[] = []): RuleOutcome => ({
  rule: saved,
  changed_count,
  held_back,
});
const older = (count: number): HeldBack => ({
  rule_id: 'r1',
  text: 'CONTINENTE',
  category_id: 'Supermercado',
  category_name: 'Supermercado',
  transaction_count: count,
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
  rules = [
    rule(1, 'CONTINENTE', 'Supermercado'),
    rule(2, 'ORDENADO', 'Salário', { direction: 'in' }),
    rule(5, 'FARMÁCIA SÃO JOÃO', 'Saúde', { origin: 'own', direction: 'both', decided_count: 0 }),
    rule(9, '<b>CONTINENTE</b> MAIA', 'Saúde', { origin: 'own', decided_count: 1036 }),
  ];
  addresses = [];
  answers.list.mockReset().mockImplementation((limit, offset) =>
    json(200, { items: rules.slice(offset, offset + limit), total_count: rules.length }),
  );
  answers.categories.mockReset().mockImplementation(() => json(200, CATEGORIES));
  answers.preview
    .mockReset()
    .mockImplementation(() => json(200, { match_count: 4, applies_count: 4, held_back: [], examples: [] }));
  answers.create.mockReset().mockImplementation((body) => {
    const input = body as Pick<Rule, 'text' | 'direction' | 'category_id'>;
    const created = rule(10, input.text, input.category_id, { origin: 'own', direction: input.direction });
    rules = [...rules, created];
    return json(201, outcome(created, 4));
  });
  answers.change.mockReset().mockImplementation((id, body) => {
    const input = body as Partial<Rule>;
    rules = rules.map((one) => (one.id === id ? { ...one, ...input, category_name: input.category_id! } : one));
    return json(200, outcome(rules.find((one) => one.id === id)!, 1));
  });
  answers.remove.mockReset().mockImplementation((id) => {
    rules = rules.filter((one) => one.id !== id);
    return json(200, { changed_count: 2 });
  });
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    addresses.push(decodeURIComponent(address));
    const { pathname, searchParams } = new URL(address, 'http://127.0.0.1');
    const body = () => JSON.parse(String(options.body)) as unknown;
    const id = /^\/api\/rules\/(r\d+)$/.exec(pathname)?.[1];
    switch (`${options.method ?? 'GET'} ${id ? '/api/rules/{ruleId}' : pathname}`) {
      case 'GET /api/session':
        return new Response(null, { status: 204 });
      case 'GET /api/categories':
        return answers.categories();
      case 'GET /api/rules':
        return answers.list(Number(searchParams.get('limit')), Number(searchParams.get('offset')));
      case 'POST /api/rules/preview':
        return answers.preview(body());
      case 'POST /api/rules':
        return answers.create(body());
      case 'PATCH /api/rules/{ruleId}':
        return answers.change(id!, body());
      case 'DELETE /api/rules/{ruleId}':
        return answers.remove(id!);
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
    <MemoryRouter initialEntries={['/regras']}>
      <Shell>
        <RulesScreen />
      </Shell>
    </MemoryRouter>,
  );
  await waitFor(() => expect(button(copy.create).disabled).toBe(false));
  await waitFor(() => expect(screen.getByRole('table').getAttribute('aria-busy')).toBeNull());
}
const button = (name: string) => screen.getByRole<HTMLButtonElement>('button', { name });
const search = () => screen.getByRole<HTMLInputElement>('searchbox', { name: 'Procurar' });
const filter = () => screen.getByRole<HTMLSelectElement>('combobox', { name: 'Categoria' });
const rows = () =>
  within(screen.getByRole('table'))
    .getAllByRole('row')
    .slice(1)
    .map((row) => [...row.children].slice(0, 5).map(({ textContent }) => textContent));
/** The order and the text of each rule shown. */
const shown = () => rows().map(([order, text]) => `${order} ${text}`);
const dialog = () => within(screen.getByRole('dialog'));
const field = () => dialog().getByRole<HTMLInputElement>('textbox', { name: 'Texto' });
const notice = () => [...document.querySelectorAll('.notice p')].map(({ textContent }) => textContent);
/** The question knows how many movements the rule decides now. */
const counted = () => waitFor(() => expect(button('Eliminar regra').getAttribute('aria-disabled')).toBeNull());
const heading = () => screen.getByRole('heading', { level: 2, name: copy.list.heading });

test('S-004/AC-7: every rule, oldest first, with what it does and how many movements it decides', async () => {
  await open();
  expect(screen.getByRole('heading', { level: 1, name: 'Regras' })).toBeDefined();
  expect(
    screen.getByText(
      'As regras estão ordenadas da mais antiga para a mais recente. Quando várias regras correspondem ao mesmo movimento, aplica-se a mais antiga.',
    ),
  ).toBeDefined();
  expect(rows()).toEqual([
    ['1', 'CONTINENTE', 'Saídas', 'Supermercado', '1 movimento'],
    ['2', 'ORDENADO', 'Entradas', 'Salário', '2 movimentos'],
    ['3', 'FARMÁCIA SÃO JOÃO Criada por si', 'Ambas', 'Saúde', '0 movimentos'],
    // From a person: shown as text.
    ['4', '<b>CONTINENTE</b> MAIA Criada por si', 'Saídas', 'Saúde', '1\u00a0036 movimentos'],
  ]);
  expect(screen.getByRole('columnheader', { name: 'N.º de movimentos Movimentos que esta regra decide' })).toBeDefined();
  expect(screen.getByText('4 regras')).toBeDefined();
});

test('S-004/AC-7: searching by text and by category keeps the order and the position, and is never sent', async () => {
  await open();
  const asked = addresses.length;
  await userEvent.type(search(), 'continente');
  expect(shown()).toEqual(['1 CONTINENTE', '4 <b>CONTINENTE</b> MAIA Criada por si']);
  expect(screen.getByText('2 de 4 regras')).toBeDefined();
  // Without accents, case or repeated spaces; also in the name of the category.
  await userEvent.clear(search());
  await userEvent.type(search(), 'farmacia  sao');
  expect(shown()).toEqual(['3 FARMÁCIA SÃO JOÃO Criada por si']);
  await userEvent.clear(search());
  await userEvent.type(search(), 'SAUDE');
  expect(shown()).toHaveLength(2);
  await userEvent.selectOptions(filter(), 'Salário');
  expect(screen.getByText('Nenhuma regra corresponde à procura.')).toBeDefined();
  expect(screen.queryByRole('table')).toBeNull();
  await userEvent.click(button(copy.list.showAll));
  expect(shown()).toHaveLength(4);
  expect(document.activeElement).toBe(search());
  await userEvent.selectOptions(filter(), 'Saúde');
  expect(shown().map((line) => line[0])).toEqual(['3', '4']);
  // What has no category is not something a rule gives.
  expect([...filter().options].map(({ text }) => text)).not.toContain('Por categorizar');
  expect(addresses).toHaveLength(asked);
});

test('her own rules at a glance; and, when she has none, where these came from', async () => {
  await open();
  await userEvent.click(screen.getByRole('checkbox', { name: 'Só as que criei (2)' }));
  expect(shown().map((line) => line[0])).toEqual(['3', '4']);
  cleanup();
  rules = rules.slice(0, 2);
  await open();
  expect(screen.getByText(copy.list.noneOwn)).toBeDefined();
  expect(screen.queryByRole('checkbox')).toBeNull();
});

test('more rules than one page: all of them are read, in order', async () => {
  rules = Array.from({ length: 450 }, (_, index) => rule(index + 1, `LOJA ${index + 1}`, 'Saúde'));
  await open();
  expect(answers.list.mock.calls).toEqual([[200, 0], [200, 200], [200, 400]]);
  expect(shown()).toHaveLength(450);
  expect(shown().at(-1)).toBe('450 LOJA 450');
});

test('no rule at all: said, and there is nothing to search', async () => {
  rules = [];
  await open();
  expect(screen.getByText(copy.list.none)).toBeDefined();
  expect(screen.queryByRole('searchbox')).toBeNull();
});

test('what could not be read is asked for again with one button', async () => {
  answers.list.mockImplementationOnce(() => problem());
  answers.categories.mockImplementationOnce(() => problem());
  render(
    <MemoryRouter>
      <Shell>
        <RulesScreen />
      </Shell>
    </MemoryRouter>,
  );
  await screen.findByRole('alert');
  await waitFor(() => expect(screen.queryByRole('table')).toBeNull());
  expect(button(copy.create).disabled).toBe(true);
  await userEvent.click(button(messages.errors.retry));
  await waitFor(() => expect(button(copy.create).disabled).toBe(false));
  expect(rows()).toHaveLength(4);
  expect(screen.queryByRole('alert')).toBeNull();
});

test('S-004/AC-10: a new rule asks for its text and its category, shows its numbers, and is the newest', async () => {
  await open();
  await userEvent.click(button('Nova regra'));
  expect(document.activeElement).toBe(field());
  expect(dialog().getByRole<HTMLInputElement>('radio', { name: 'Ambas' }).checked).toBe(true);
  await userEvent.click(dialog().getByRole('button', { name: 'Guardar regra' }));
  expect(dialog().getAllByRole('alert').map(({ textContent }) => textContent)).toEqual([
    'O texto da regra tem de ter pelo menos 3 caracteres.',
    'Escolha uma categoria.',
  ]);
  expect(document.activeElement).toBe(field());

  await userEvent.type(field(), 'GINASIO');
  await dialog().findByText('4 passam para a categoria que escolher.');
  expect(dialog().getByText('Esta regra corresponde a 4 movimentos existentes.')).toBeDefined();
  // Once typing stopped, and not at every letter.
  expect(answers.preview).toHaveBeenCalledExactlyOnceWith({ text: 'GINASIO', direction: 'both' });
  await userEvent.keyboard('{Enter}');
  const category = dialog().getByRole<HTMLSelectElement>('combobox', { name: 'Categoria' });
  expect(document.activeElement).toBe(category);
  expect([...category.options].map(({ text }) => text)).toEqual([
    'Escolha a categoria',
    'Supermercado',
    'Saúde',
    'Salário',
  ]);
  expect(answers.create).not.toHaveBeenCalled();
  await userEvent.selectOptions(category, 'Saúde');
  expect(dialog().queryByRole('alert')).toBeNull();
  expect(dialog().getByText(/^4 passam para a categoria/).textContent).toBe('4 passam para a categoria «Saúde».');
  await userEvent.click(dialog().getByRole('button', { name: 'Guardar regra' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(answers.create).toHaveBeenCalledExactlyOnceWith({ text: 'GINASIO', direction: 'both', category_id: 'Saúde' });
  expect(notice()).toEqual(['Regra «GINASIO» → Saúde guardada. 4 movimentos foram alterados.']);
  await waitFor(() => expect(answers.list).toHaveBeenCalledTimes(2));
  expect(shown().at(-1)).toBe('5 GINASIO Criada por si');
  expect(addresses.filter((address) => /GINASIO/i.test(address))).toEqual([]);
});

test.each([
  ['new, nothing yet', 'Nova regra', 0, [], ['Regra «NOVA» → Saúde guardada. Vai aplicar-se aos próximos movimentos que importar.']],
  ['changed, nothing', 'Alterar a regra «ORDENADO»', 0, [], ['Regra «ORDENADO» → Salário guardada. Nenhum movimento mudou.']],
  [
    'new, held back',
    'Nova regra',
    0,
    [older(3)],
    [
      'Regra «NOVA» → Saúde guardada. Nenhum movimento mudou.',
      '3 movimentos que correspondem não foram alterados, porque a regra mais antiga «CONTINENTE» → Supermercado já os decide.',
      'Uma regra mais antiga tem sempre prioridade. Para que a nova regra se aplique a esses movimentos, altere ou elimine a regra mais antiga.',
    ],
  ],
  [
    'changed, one held back',
    'Alterar a regra «ORDENADO»',
    1,
    [older(1)],
    [
      'Regra «ORDENADO» → Salário guardada. 1 movimento foi alterado.',
      '1 movimento que corresponde não foi alterado, porque a regra mais antiga «CONTINENTE» → Supermercado já o decide.',
      'Uma regra mais antiga tem sempre prioridade. Para que esta regra se aplique a esse movimento, altere ou elimine a regra mais antiga.',
    ],
  ],
])('what happened is said and stays until she closes it: %s', async (_what, opener, changed, held, expected) => {
  await open();
  answers.create.mockImplementationOnce(() => json(201, outcome(rule(10, 'NOVA', 'Saúde'), changed, held)));
  answers.change.mockImplementationOnce(() => json(200, outcome(rules[1]!, changed, held)));
  await userEvent.click(button(opener));
  await userEvent.type(field(), 'NOVA');
  await userEvent.selectOptions(dialog().getByRole('combobox'), 'Saúde');
  await userEvent.click(dialog().getByRole('button', { name: 'Guardar regra' }));
  await waitFor(() => expect(notice()).toEqual(expected));
  await userEvent.click(button(messages.message.close));
  expect(notice()).toEqual([]);
});

test('S-004/AC-8: a change starts with what the rule is, is counted at its own age, and keeps its place', async () => {
  await open();
  await userEvent.click(button('Alterar a regra «ORDENADO»'));
  expect(field().value).toBe('ORDENADO');
  expect(field().selectionStart).toBe(8);
  expect(dialog().getByRole<HTMLInputElement>('radio', { name: 'Entradas' }).checked).toBe(true);
  expect(dialog().getByRole<HTMLSelectElement>('combobox').value).toBe('Salário');
  const line = await dialog().findByText(/^4 ficam na categoria/);
  expect(line.textContent).toBe('4 ficam na categoria «Salário».');
  expect(answers.preview).toHaveBeenCalledExactlyOnceWith({ text: 'ORDENADO', direction: 'in', rule_id: 'r2' });
  expect(
    dialog().getByText('Os movimentos que deixarem de corresponder voltam a ser avaliados pelas outras regras.'),
  ).toBeDefined();
  await userEvent.type(field(), ' EMPRESA{Enter}');
  await waitFor(() => expect(notice()).toEqual(['Regra «ORDENADO EMPRESA» → Salário guardada. 1 movimento foi alterado.']));
  expect(answers.change).toHaveBeenCalledExactlyOnceWith('r2', {
    text: 'ORDENADO EMPRESA',
    direction: 'in',
    category_id: 'Salário',
  });
  expect(shown()[1]).toBe('2 ORDENADO EMPRESA');
  // Back to the same row.
  await waitFor(() => expect(document.activeElement).toBe(button('Alterar a regra «ORDENADO EMPRESA»')));
});

test('a change that takes the rule out of what is searched: the focus rests on the heading, and Tab goes on', async () => {
  await open();
  await userEvent.type(search(), 'saude');
  await userEvent.click(button('Alterar a regra «FARMÁCIA SÃO JOÃO»'));
  await userEvent.selectOptions(dialog().getByRole('combobox'), 'Supermercado');
  await userEvent.click(dialog().getByRole('button', { name: 'Guardar regra' }));
  await waitFor(() => expect(shown()).toHaveLength(1));
  await waitFor(() => expect(document.activeElement).toBe(heading()));
  await userEvent.tab();
  expect(document.activeElement).toBe(button('Alterar a regra «<b>CONTINENTE</b> MAIA»'));
});

test('a rule that is not saved keeps what she typed, and can be tried again', async () => {
  await open();
  await userEvent.click(button('Alterar a regra «ORDENADO»'));
  await userEvent.type(field(), ' X');
  for (const [failure, text] of [
    [problem(), copy.form.failed],
    [problem(422, 'rule_text_too_short'), copy.tooShort],
  ] as const) {
    answers.change.mockImplementationOnce(() => failure);
    await userEvent.click(dialog().getByRole('button', { name: 'Guardar regra' }));
    expect((await dialog().findByRole('alert')).textContent).toContain(text);
    expect(field().value).toBe('ORDENADO X');
  }
  await userEvent.click(dialog().getByRole('button', { name: 'Cancelar' }));
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(shown()[1]).toBe('2 ORDENADO');
  expect(notice()).toEqual([]);
});

test('S-004/AC-9: deleting says what will happen first, starts on "Cancelar", and says what happened', async () => {
  await open();
  await userEvent.click(button('Eliminar a regra «ORDENADO»'));
  const question = screen.getByRole('alertdialog', { name: 'Eliminar a regra «ORDENADO»?' });
  await counted();
  expect([...question.querySelectorAll('p')].map(({ textContent }) => textContent)).toEqual([
    'Neste momento decide 2 movimentos.',
    'Os movimentos que ela categorizou voltam a ser avaliados pelas outras regras; aplica-se a mais antiga que corresponder.',
    'Os que não corresponderem a nenhuma ficam por categorizar. Os movimentos com categoria escolhida à mão ficam como estão.',
    'Não é possível desfazer a eliminação. Esta regra veio com a aplicação: se a criar de novo, passa a contar como a mais recente.',
  ]);
  expect(document.activeElement).toBe(button('Cancelar'));
  await userEvent.click(button('Cancelar'));
  expect(answers.remove).not.toHaveBeenCalled();
  expect(shown()).toHaveLength(4);

  await userEvent.click(button('Eliminar a regra «ORDENADO»'));
  await counted();
  await userEvent.click(button('Eliminar regra'));
  await waitFor(() => expect(notice()).toEqual(['Regra «ORDENADO» → Salário eliminada. 2 movimentos foram alterados.', copy.deletion.byHand]));
  expect(answers.remove).toHaveBeenCalledExactlyOnceWith('r2');
  expect(shown()).toEqual(['1 CONTINENTE', '2 FARMÁCIA SÃO JOÃO Criada por si', '3 <b>CONTINENTE</b> MAIA Criada por si']);
  expect(document.activeElement).toBe(heading());
  // The one that took its place.
  await userEvent.tab();
  expect(document.activeElement).toBe(button('Alterar a regra «FARMÁCIA SÃO JOÃO»'));
});

test('a rule that decides nothing, and one whose deletion fails', async () => {
  await open();
  await userEvent.click(button('Eliminar a regra «FARMÁCIA SÃO JOÃO»'));
  await screen.findByText('Neste momento não decide nenhum movimento.');
  // Her own: final too, without a word about the application.
  expect(screen.getByText('Não é possível desfazer a eliminação.')).toBeDefined();
  answers.remove.mockImplementationOnce(() => problem());
  await userEvent.click(button('Eliminar regra'));
  expect((await screen.findByRole('alert')).textContent).toContain(copy.deletion.failed);
  expect(screen.getByRole('alertdialog')).toBeDefined();
  answers.remove.mockImplementationOnce(() => json(200, { changed_count: 0 }));
  await userEvent.click(button('Eliminar regra'));
  await waitFor(() => expect(notice()).toEqual(['Regra «FARMÁCIA SÃO JOÃO» → Saúde eliminada. Nenhum movimento mudou.', copy.deletion.byHand]));
});

test('while a rule is being deleted nothing else can be done', async () => {
  await open();
  let finish!: (answer: Response) => void;
  answers.remove.mockReturnValueOnce(new Promise((resolve) => (finish = resolve)));
  await userEvent.click(button('Eliminar a regra «ORDENADO»'));
  await counted();
  await userEvent.click(button('Eliminar regra'));
  await userEvent.click(button('A eliminar…'));
  fireEvent(screen.getByRole('alertdialog'), new Event('cancel', { cancelable: true }));
  expect(screen.getByRole('alertdialog')).toBeDefined();
  expect(answers.remove).toHaveBeenCalledTimes(1);
  await act(async () => finish(json(200, { changed_count: 1 })));
  expect(notice()).toEqual(['Regra «ORDENADO» → Salário eliminada. 1 movimento foi alterado.', copy.deletion.byHand]);
});

test.each([
  ['deleting it', 'Eliminar a regra «ORDENADO»', 'Eliminar regra'],
  ['changing it', 'Alterar a regra «ORDENADO»', 'Guardar regra'],
])('a rule already gone when %s: said, and the list is read again', async (_what, opener, confirm) => {
  await open();
  const gone = () => problem(404, 'not_found');
  await userEvent.click(button(opener));
  if (confirm === 'Eliminar regra') await counted();
  rules = rules.filter(({ id }) => id !== 'r2');
  answers.remove.mockImplementationOnce(gone);
  answers.change.mockImplementationOnce(gone);
  await userEvent.click(button(confirm));
  await waitFor(() => expect(notice()).toEqual(['Esta regra já não existe.']));
  await waitFor(() => expect(shown()).toHaveLength(3));
  expect(screen.queryByText('ORDENADO')).toBeNull();
  expect(document.activeElement).toBe(heading());
});

test('a rule already gone when its numbers are asked for', async () => {
  await open();
  answers.preview.mockImplementationOnce(() => problem(404, 'not_found'));
  rules = rules.filter(({ id }) => id !== 'r2');
  await userEvent.click(button('Alterar a regra «ORDENADO»'));
  await waitFor(() => expect(notice()).toEqual(['Esta regra já não existe.']));
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('how many movements the rule decides is read when the question opens', async () => {
  await open();
  // An import in another window, since the list was read.
  rules = rules.map((one) => (one.id === 'r2' ? { ...one, decided_count: 40 } : one));
  let arrive!: () => void;
  answers.list.mockImplementationOnce(
    () => new Promise((resolve) => (arrive = () => resolve(json(200, { items: rules, total_count: rules.length })))),
  );
  await userEvent.click(button('Eliminar a regra «ORDENADO»'));
  expect(screen.getByText('A contar os movimentos que decide…')).toBeDefined();
  expect(screen.queryByText(/^Neste momento/)).toBeNull();
  // She sees the number before she can say yes.
  expect(document.activeElement).toBe(button('Cancelar'));
  await userEvent.click(button('Eliminar regra'));
  expect(answers.remove).not.toHaveBeenCalled();
  await act(async () => arrive());
  expect(screen.getByText('Neste momento decide 40 movimentos.')).toBeDefined();
  expect(button('Eliminar regra').getAttribute('aria-disabled')).toBeNull();
  await userEvent.click(button('Cancelar'));
  expect(rows()[1]![4]).toBe('40 movimentos');
});

test('a number that cannot be read is asked for again; a rule gone by then is said to be', async () => {
  await open();
  answers.list.mockImplementationOnce(() => problem());
  await userEvent.click(button('Eliminar a regra «ORDENADO»'));
  await screen.findByText('Não foi possível contar os movimentos que esta regra decide.');
  expect(button('Eliminar regra').getAttribute('aria-disabled')).toBe('true');
  rules = rules.filter(({ id }) => id !== 'r2');
  await userEvent.click(button(messages.errors.retry));
  await waitFor(() => expect(notice()).toEqual(['Esta regra já não existe.']));
  expect(screen.queryByRole('alertdialog')).toBeNull();
  expect(answers.remove).not.toHaveBeenCalled();
});

test('SP-008/TC-1: every change says how many movements leave the rule, as the application counts them', async () => {
  const released: Record<string, number> = { ORDENADO: 0, OUTRO: 1036, 'ORDENADO X': 1 };
  answers.preview.mockImplementation((body) =>
    json(200, { match_count: 3, applies_count: 3, released_count: released[(body as Rule).text]!, held_back: [], examples: [] }),
  );
  await open();
  await userEvent.click(button('Alterar a regra «ORDENADO»'));
  const preview = () => dialog().getByRole('status').textContent;
  await waitFor(() => expect(preview()).toContain('3 ficam na categoria «Salário».'));
  expect(preview()).not.toMatch(/deixam? esta regra/);
  // Also when it takes others at the same time.
  fireEvent.change(field(), { target: { value: 'OUTRO' } });
  await waitFor(() => expect(preview()).toContain('1\u00a0036 movimentos deixam esta regra.'));
  fireEvent.change(field(), { target: { value: 'ORDENADO X' } });
  await waitFor(() => expect(preview()).toContain('1 movimento deixa esta regra.'));
});

const left = (transaction_count: number, ...examples: [string, number][]) => ({
  transaction_count,
  examples: examples.map(([description, count]) => ({ description, count })),
});
const leftSaid = () => [...document.querySelectorAll('.notice p, .notice li')].slice(1).map(({ textContent }) => textContent);

test('SP-008/TC-2: after another category, what she chose by hand stays in the one the rule had, with the way there', async () => {
  await open();
  answers.change.mockImplementationOnce(() =>
    json(200, { ...outcome({ ...rules[1]!, category_id: 'Saúde', category_name: 'Saúde' }, 4), left_by_hand: left(1, ['TRF ORDENADO <b>X</b>', 1]) }),
  );
  await userEvent.click(button('Alterar a regra «ORDENADO»'));
  await userEvent.selectOptions(dialog().getByRole('combobox'), 'Saúde');
  await userEvent.click(dialog().getByRole('button', { name: 'Guardar regra' }));
  await waitFor(() =>
    expect(leftSaid()).toEqual([
      '1 movimento que escolheu à mão continua em «Salário». Ver os movimentos de «Salário»',
      'TRF ORDENADO <b>X</b>',
    ]),
  );
  expect(screen.getByRole('link', { name: 'Ver os movimentos de «Salário»' }).getAttribute('href')).toBe(
    '/movimentos?category_id=Sal%C3%A1rio',
  );
});

test('SP-008/TC-2: after a deletion, how many stay and which, up to five', async () => {
  await open();
  answers.remove.mockImplementationOnce(() =>
    json(200, { changed_count: 2, left_by_hand: left(14, ['A', 4], ['B', 2], ['C', 1], ['D', 1], ['E', 1]) }),
  );
  await userEvent.click(button('Eliminar a regra «CONTINENTE»'));
  await counted();
  await userEvent.click(button('Eliminar regra'));
  await waitFor(() =>
    expect(leftSaid()).toEqual([
      '14 movimentos que escolheu à mão continuam em «Supermercado». Ver os movimentos de «Supermercado»',
      'A4 movimentos',
      'B2 movimentos',
      'C',
      'D',
      'E',
      'E mais 5.',
    ]),
  );
});
