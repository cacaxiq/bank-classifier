import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { afterEach, beforeAll, beforeEach, expect, test, vi } from 'vitest';
import { ApiFailure, type HeldBack, type RuleOutcome, type RulePreview, type RuleProposal } from '../../api/client';
import { messages } from '../../messages';
import { RuleCreatedMessage } from './RuleCreatedMessage';
import { RuleDialog } from './RuleDialog';

const copy = messages.rules;

const older = (text: string, category_name: string, transaction_count: number): HeldBack => ({
  rule_id: text,
  text,
  category_id: category_name,
  category_name,
  transaction_count,
});
type Example = RulePreview['examples'][number];
const preview = (applies: number, held_back: HeldBack[] = [], examples: Example[] = []): RulePreview => ({
  examples,
  match_count: applies + held_back.reduce((sum, { transaction_count }) => sum + transaction_count, 0),
  applies_count: applies,
  held_back,
});
const outcome = (changed_count: number, held_back: HeldBack[] = []): RuleOutcome => ({
  rule: {
    id: 'nova',
    text: 'GINASIO',
    direction: 'out',
    category_id: 'lazer',
    category_name: 'Lazer e cultura',
    origin: 'own',
    sequence: 41,
    decided_count: changed_count,
  },
  changed_count,
  held_back,
});
const CORRECTED = 'COMPRA 4821 GINASIO FITUP PORTO';
const PROPOSAL: RuleProposal = { text: 'GINASIO FITUP PORTO', direction: 'out', preview: preview(2) };

type Answer = Response | Promise<Response>;
const answers = { preview: vi.fn<(body: unknown) => Answer>(), create: vi.fn<(body: unknown) => Answer>() };
const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const problem = (status: number, code: string) => json(status, { type: 'about:blank', title: '', status, code });

beforeAll(() => {
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '');
  };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open');
  };
});
beforeEach(() => {
  answers.preview.mockReset().mockImplementation(() => json(200, preview(5)));
  answers.create.mockReset().mockImplementation(() => json(201, outcome(5)));
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    if (address === '/api/session') return new Response(null, { status: 204 });
    expect(options.method).toBe('POST');
    // The text of a rule is never in the address.
    const answer = { '/api/rules/preview': answers.preview, '/api/rules': answers.create }[address];
    return answer!(JSON.parse(String(options.body)));
  });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

function open(proposal: Omit<RuleProposal, 'preview'> & { preview?: RulePreview } = PROPOSAL) {
  const declined = vi.fn();
  const created = vi.fn();
  render(
    <RuleDialog
      description={CORRECTED}
      proposal={proposal}
      category={{ id: 'lazer', name: 'Lazer e cultura' }}
      onDeclined={declined}
      onCreated={created}
    />,
  );
  return { declined, created };
}
const field = () => screen.getByRole<HTMLInputElement>('textbox', { name: copy.proposal.text });
const block = () => within(screen.getByRole('dialog')).getByRole('status');
const submit = () => screen.getByRole('button', { name: 'Criar regra' });
const write = (text: string) => fireEvent.change(field(), { target: { value: text } });
/** Typing stopped long enough ago, and the answers arrived. */
const pause = () => act(() => vi.advanceTimersByTimeAsync(1000));

test('S-003/AC-2, AC-9: opens on the proposal, with its direction and its numbers, and asks for nothing', async () => {
  vi.useFakeTimers();
  open();
  expect(screen.getByRole('dialog', { name: 'Criar uma regra?' })).toBeDefined();
  expect(field().value).toBe('GINASIO FITUP PORTO');
  expect(document.activeElement).toBe(field());
  // Ready to be shortened from its end.
  expect([field().selectionStart, field().selectionEnd]).toEqual([19, 19]);
  const choice = within(screen.getByRole('group', { name: 'Aplica-se a' }));
  expect(
    choice.getAllByRole<HTMLInputElement>('radio').map(({ checked, labels }) => [labels![0]!.textContent, checked]),
  ).toEqual([['Entradas', false], ['Saídas', true], ['Ambas', false]]);
  expect(block().textContent).toBe(
    'Esta regra corresponde a 2 outros movimentos existentes.2 passam para a categoria «Lazer e cultura».',
  );
  await pause();
  expect(answers.preview).not.toHaveBeenCalled();
});

test('S-003/AC-2: the numbers follow the text once typing stops, and the direction', async () => {
  vi.useFakeTimers();
  open();
  write('GINASIO FITUP');
  write('GINASIO');
  expect(block().getAttribute('aria-busy')).toBe('true');
  expect(answers.preview).not.toHaveBeenCalled();
  answers.preview.mockImplementationOnce(() => json(200, preview(1, [older('GINASIO', 'Saúde', 1), older('FITUP', 'Outros', 12)])));
  await pause();
  expect(answers.preview).toHaveBeenCalledExactlyOnceWith({ text: 'GINASIO', direction: 'out' });
  expect(block().getAttribute('aria-busy')).toBeNull();
  const paragraphs = [...block().querySelectorAll('p, li')].map(({ textContent }) => textContent);
  expect(paragraphs).toEqual([
    'Esta regra corresponde a 14 outros movimentos existentes.',
    '1 passa para a categoria «Lazer e cultura».',
    '13 não mudam, porque uma regra mais antiga já os decide:',
    '«GINASIO» → Saúde: 1 movimento',
    '«FITUP» → Outros: 12 movimentos',
    'Uma regra mais antiga tem sempre prioridade.',
  ]);

  fireEvent.click(screen.getByRole('radio', { name: 'Ambas' }));
  await pause();
  expect(answers.preview).toHaveBeenLastCalledWith({ text: 'GINASIO', direction: 'both' });
});

test('an answer to an earlier text is dropped', async () => {
  vi.useFakeTimers();
  open();
  let late!: (answer: Response) => void;
  answers.preview.mockReturnValueOnce(new Promise((resolve) => (late = resolve)));
  write('GIN');
  await pause();
  write('GINASIO');
  await pause();
  expect(block().textContent).toContain('5 outros movimentos');
  late(json(200, preview(99)));
  await pause();
  expect(block().textContent).toContain('5 outros movimentos');
});

test('one movement, none, and one held back are said in the singular', async () => {
  vi.useFakeTimers();
  open({ ...PROPOSAL, preview: preview(0, [older('GINASIO', 'Saúde', 1)]) });
  expect(block().textContent).toContain('Esta regra corresponde a 1 outro movimento existente.');
  expect(block().textContent).toContain('1 não muda, porque uma regra mais antiga já o decide:');
  cleanup();
  open({ ...PROPOSAL, preview: preview(0) });
  expect(block().textContent).toContain('Esta regra corresponde a 0 outros movimentos existentes.');
  expect(block().textContent).toContain(copy.preview.later);
  expect(block().querySelector('li')).toBeNull();
});

test('she sees the movement she corrected, and which ones change, the most frequent first', async () => {
  vi.useFakeTimers();
  open({
    ...PROPOSAL,
    preview: preview(9, [older('GINASIO', 'Saúde', 1)], [
      { description: 'COMPRA 1234 <b>GINASIO</b> MAIA', count: 3 },
      { description: 'COMPRA 5555 GINASIO PORTO', count: 1 },
    ]),
  });
  expect(within(screen.getByRole('dialog')).getByText(CORRECTED)).toBeDefined();
  const examples = within(block()).getByRole('list', { name: copy.preview.examples });
  expect([...examples.children].map(({ textContent }) => textContent)).toEqual([
    'COMPRA 1234 <b>GINASIO</b> MAIA3 movimentos',
    'COMPRA 5555 GINASIO PORTO',
  ]);
  // 9 change and 4 are shown.
  expect(block().textContent).toContain('E mais 5.');
  // Other numbers, other examples; none when nothing changes.
  answers.preview.mockImplementationOnce(() => json(200, preview(0)));
  write('GINASIO MAIA');
  await pause();
  expect(within(block()).queryByRole('list')).toBeNull();
  expect(block().textContent).not.toContain('E mais');
});

test('a proposal that had to wait shows no numbers until it has new ones', async () => {
  vi.useFakeTimers();
  open({ text: PROPOSAL.text, direction: 'out' });
  expect(block().textContent).toBe(messages.loading);
  await act(() => vi.advanceTimersByTimeAsync(1));
  expect(answers.preview).toHaveBeenCalledExactlyOnceWith({ text: 'GINASIO FITUP PORTO', direction: 'out' });
  expect(block().textContent).toContain('5 outros movimentos');
});

test('a rule that changes nothing now is saved, and says when it will count', () => {
  expect(shown(0).text).toEqual(['Regra «GINASIO» → Lazer e cultura guardada. Vai aplicar-se aos próximos movimentos que importar.']);
});

test.each([
  ['nothing', ''],
  ['two letters', 'AB'],
  ['one letter between spaces', '   A   '],
  ['two letters with their accents apart', 'a\u0301e\u0301'],
])('S-003/AC-8: %s is too short: said beside the field, without a request', async (_what, text) => {
  vi.useFakeTimers();
  const { created } = open();
  write(text);
  await pause();
  expect(block().textContent).toBe(copy.preview.tooShort);
  fireEvent.click(submit());
  await pause();
  expect(screen.getByRole('alert').textContent).toBe('O texto da regra tem de ter pelo menos 3 caracteres.');
  expect(field().getAttribute('aria-invalid')).toBe('true');
  expect(document.activeElement).toBe(field());
  expect(answers.preview).not.toHaveBeenCalled();
  expect(answers.create).not.toHaveBeenCalled();
  expect(created).not.toHaveBeenCalled();
});

test('a text of signs only is refused, with its own reason', async () => {
  open();
  write('...');
  expect(block().textContent).toBe(copy.preview.noLetters);
  await userEvent.click(submit());
  expect(screen.getByRole('alert').textContent).toBe('O texto da regra tem de ter letras ou algarismos.');
  expect(document.activeElement).toBe(field());
  expect(answers.create).not.toHaveBeenCalled();
});

test('SP-006/TC-4: a refusal of the application about the text is said the same way', async () => {
  answers.create.mockImplementationOnce(() => problem(422, 'rule_text_too_short'));
  open();
  await userEvent.click(submit());
  expect((await screen.findByRole('alert')).textContent).toBe(copy.tooShort);
});

test('S-003/AC-3: Enter creates the rule as it is written, once, and hands over the outcome', async () => {
  const { created, declined } = open();
  let finish!: (answer: Response) => void;
  answers.create.mockReturnValueOnce(new Promise((resolve) => (finish = resolve)));
  await userEvent.keyboard('{Backspace>6/}');
  // The Enter of the choice of category, still held, does nothing.
  expect(fireEvent.keyDown(field(), { key: 'Enter', repeat: true })).toBe(false);
  await userEvent.keyboard('{Enter}');
  const button = screen.getByRole('button', { name: 'A criar…' });
  await userEvent.click(button);
  // While it is being created nothing closes the dialog.
  fireEvent(screen.getByRole('dialog'), new Event('cancel', { cancelable: true }));
  expect(declined).not.toHaveBeenCalled();
  finish(json(201, outcome(3)));
  await vi.waitFor(() => expect(created).toHaveBeenCalledExactlyOnceWith(outcome(3)));
  expect(answers.create).toHaveBeenCalledExactlyOnceWith({
    text: 'GINASIO FITUP',
    direction: 'out',
    category_id: 'lazer',
  });
});

test('S-003/AC-5: declined by its button or by Escape, no rule is created', async () => {
  const { declined } = open();
  await userEvent.click(screen.getByRole('button', { name: 'Não criar regra' }));
  fireEvent(screen.getByRole('dialog'), new Event('cancel', { cancelable: true }));
  expect(declined).toHaveBeenCalledTimes(2);
  expect(answers.create).not.toHaveBeenCalled();
});

test('SP-006/TC-3: a rule that could not be created keeps what she typed', async () => {
  answers.create.mockImplementationOnce(() => problem(500, 'unexpected_error'));
  const { created } = open();
  await userEvent.type(field(), ' X');
  await userEvent.click(screen.getByRole('radio', { name: 'Ambas' }));
  await userEvent.click(submit());
  expect((await screen.findByRole('alert')).textContent).toContain('Não foi possível criar a regra. Tente de novo.');
  expect(field().value).toBe('GINASIO FITUP PORTO X');
  expect(screen.getByRole<HTMLInputElement>('radio', { name: 'Ambas' }).checked).toBe(true);
  expect(created).not.toHaveBeenCalled();
  await userEvent.click(submit());
  await vi.waitFor(() => expect(created).toHaveBeenCalledTimes(1));
});

test('numbers that could not be read say so, can be asked for again, and do not stop the rule', async () => {
  vi.useFakeTimers();
  open();
  answers.preview.mockImplementationOnce(() => problem(500, 'unexpected_error'));
  write('GINASIO');
  await pause();
  expect(block().textContent).toContain(copy.preview.failed);
  fireEvent.click(screen.getByRole('button', { name: messages.errors.retry }));
  await pause();
  expect(block().textContent).toContain('5 outros movimentos');
  expect(answers.preview).toHaveBeenCalledTimes(2);
});

const message = () => ({
  outcome: outcome(3, [older('GIN', 'Saúde', 2)]),
  corrected: { description: CORRECTED, category_name: 'Lazer e cultura', category_kind: 'spending' as const },
  uncategorizedName: 'Por categorizar',
  onUndone: undefined as ((changed: number) => void) | undefined,
  onGiveBack: async () => {},
  onGone: vi.fn(),
  onClose: vi.fn(),
});
const shown = (changed: number, held: HeldBack[] = []) => {
  const close = vi.fn();
  const { container } = render(<RuleCreatedMessage {...message()} outcome={outcome(changed, held)} onClose={close} />, {
    wrapper: MemoryRouter,
  });
  return { close, text: [...container.querySelectorAll('p')].map(({ textContent }) => textContent) };
};

test('S-003/AC-3: with nothing held back the message says how many changed, and nothing else', async () => {
  const { text, close } = shown(1036);
  expect(text).toEqual(['Regra «GINASIO» → Lazer e cultura criada. 1\u00a0036 movimentos foram alterados.']);
  await userEvent.click(screen.getByRole('button', { name: messages.message.close }));
  expect(close).toHaveBeenCalledTimes(1);
  cleanup();
  expect(shown(1).text).toEqual(['Regra «GINASIO» → Lazer e cultura criada. 1 movimento foi alterado.']);
});

test('S-003/AC-10: what older rules kept is said rule by rule, and once what to do about it', () => {
  const advice =
    'Uma regra mais antiga tem sempre prioridade. Se quiser mudar esses movimentos, corrija-os um a um na lista. ' +
    'Ou altere ou elimine a regra mais antiga na lista de regras.';
  expect(shown(0, [older('CONTINENTE', 'Supermercado', 12), older('<b>MAIA</b>', 'Outros', 1)]).text).toEqual([
    'Regra «GINASIO» → Lazer e cultura guardada. Nenhum movimento mudou.',
    '12 movimentos que correspondem não foram alterados, porque a regra mais antiga «CONTINENTE» → Supermercado já os decide.',
    '1 movimento que corresponde não foi alterado, porque a regra mais antiga «<b>MAIA</b>» → Outros já o decide.',
    advice,
  ]);
  cleanup();
  expect(shown(0, [older('CONTINENTE', 'Supermercado', 1)]).text.at(-1)).toBe(
    'Uma regra mais antiga tem sempre prioridade. Se quiser mudar esse movimento, corrija-o na lista. ' +
      'Ou altere ou elimine a regra mais antiga na lista de regras.',
  );
});

/** The message of a rule just created, over an application that answers `remove`. */
function undoable(remove: (address: string) => Answer, more: Partial<ReturnType<typeof message>> & { earlier?: boolean } = {}) {
  const props = { ...message(), onUndone: vi.fn(), ...more };
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    if (address === '/api/session') return new Response(null, { status: 204 });
    expect(options.method).toBe('DELETE');
    return remove(address);
  });
  render(<RuleCreatedMessage {...props} />, { wrapper: MemoryRouter });
  const text = () => [...document.querySelectorAll('p')].map(({ textContent }) => textContent);
  return { ...props, text };
}
const named = (name: string) => screen.getByRole('button', { name });

test('SP-010/TC-3: the rule just created is undone here, without another question', async () => {
  const remove = vi.fn(() => json(200, { changed_count: 3 }));
  const { onUndone, text } = undoable(remove);
  expect(screen.getByRole('link', { name: 'lista de regras' }).getAttribute('href')).toBe('/regras');
  await userEvent.click(named('Anular regra'));
  expect(remove).toHaveBeenCalledExactlyOnceWith('/api/rules/nova');
  expect(onUndone).toHaveBeenCalledExactlyOnceWith(3);
  expect(text()).toEqual([
    'Regra «GINASIO» → Lazer e cultura anulada. 3 movimentos foram alterados.',
    'O movimento que corrigiu, «COMPRA 4821 GINASIO FITUP PORTO», mantém a categoria que escolheu, «Lazer e cultura». Se também estava errada, devolva-o a «Por categorizar».',
  ]);
  expect(screen.queryByRole('button', { name: 'Anular regra' })).toBeNull();
});

test('SP-010/TC-3: an undo that fails says so, the rule is there, and it can be tried again', async () => {
  let answer: () => Response = () => problem(500, 'unexpected_error');
  const { onUndone, text } = undoable(() => answer());
  await userEvent.click(named('Anular regra'));
  expect((await screen.findByRole('alert')).textContent).toBe('Não foi possível anular a regra. Tente de novo.');
  expect(text()[0]).toBe('Regra «GINASIO» → Lazer e cultura criada. 3 movimentos foram alterados.');
  expect(onUndone).not.toHaveBeenCalled();
  // Gone in the meantime counts as done.
  answer = () => problem(404, 'not_found');
  await userEvent.click(named('Anular regra'));
  expect(onUndone).toHaveBeenCalledExactlyOnceWith(0);
  expect(text()[0]).toBe('Regra «GINASIO» → Lazer e cultura anulada. Nenhum movimento foi alterado.');
});

test('after the undo the movement corrected can go back too; it can fail, and it can be gone', async () => {
  const onGiveBack = vi.fn(async () => {});
  const { text, onGone } = undoable(() => json(200, { changed_count: 1 }), { onGiveBack });
  await userEvent.click(named('Anular regra'));
  onGiveBack.mockRejectedValueOnce(new ApiFailure('unexpected_error'));
  await userEvent.click(named('Devolver o movimento'));
  expect((await screen.findByRole('alert')).textContent).toBe('Não foi possível devolver o movimento. Tente de novo.');
  await userEvent.click(named('Devolver o movimento'));
  expect(text()).toEqual(['O movimento «COMPRA 4821 GINASIO FITUP PORTO» voltou a «Por categorizar».']);
  expect(onGiveBack).toHaveBeenCalledTimes(2);
  expect(onGone).not.toHaveBeenCalled();

  cleanup();
  const other = undoable(() => json(200, { changed_count: 1 }), {
    onGiveBack: () => Promise.reject(new ApiFailure('not_found')),
  });
  await userEvent.click(named('Anular regra'));
  await userEvent.click(named('Devolver o movimento'));
  expect(other.text()).toEqual(['Este movimento já foi eliminado. A lista foi lida de novo.']);
  expect(other.onGone).toHaveBeenCalledTimes(1);
});

const LEFT_OF = 'COMPRA 4821 GINASIO FITUP PORTO';
test.each([
  ['only the movement corrected', { transaction_count: 1, examples: [{ description: LEFT_OF, count: 1 }] }, undefined, undefined],
  [
    'the movement corrected and one more like it',
    { transaction_count: 2, examples: [{ description: LEFT_OF, count: 2 }] },
    'Mais 1 movimento que escolheu à mão continua em «Lazer e cultura».',
    [LEFT_OF],
  ],
  [
    'others, and the movement corrected among those not named',
    { transaction_count: 9, examples: ['A', 'B', 'C', 'D', 'E'].map((description) => ({ description, count: 1 })) },
    'Mais 8 movimentos que escolheu à mão continuam em «Lazer e cultura».',
    ['A', 'B', 'C', 'D', 'E', 'E mais 3.'],
  ],
])('SP-008/TC-2: undoing at once does not say the same movement twice: %s', async (_what, left_by_hand, said, listed) => {
  const { text } = undoable(() => json(200, { changed_count: 3, left_by_hand }));
  await userEvent.click(named('Anular regra'));
  const about = () => text().filter((one) => one!.includes('que escolheu à mão'));
  const items = () => screen.queryAllByRole('listitem').map(({ textContent }) => textContent);
  const expected = said === undefined ? [] : [`${said} Ver os movimentos de «Lazer e cultura»`];
  expect(text()[1]).toContain('O movimento que corrigiu, «COMPRA 4821 GINASIO FITUP PORTO», mantém');
  expect(about()).toEqual(expected);
  expect(items()).toEqual(listed ?? []);
  // Giving that one back does not take the others out of sight.
  await userEvent.click(named('Devolver o movimento'));
  expect(text()[0]).toBe('O movimento «COMPRA 4821 GINASIO FITUP PORTO» voltou a «Por categorizar».');
  expect(about()).toEqual(expected);
});

test('SP-008/TC-2: the movement corrected has another category by now: those that stay are all said', async () => {
  const { text } = undoable(
    () => json(200, { changed_count: 0, left_by_hand: { transaction_count: 1, examples: [{ description: 'OUTRO GINASIO', count: 1 }] } }),
    { corrected: { description: LEFT_OF, category_name: 'Saúde', category_kind: 'spending' } },
  );
  await userEvent.click(named('Anular regra'));
  expect(text().at(-1)).toContain('1 movimento que escolheu à mão continua em «Lazer e cultura».');
});

test('once she has corrected another movement, the message only says which rule it is about', () => {
  const { text } = undoable(() => json(200, { changed_count: 1 }), { earlier: true });
  expect(text()).toEqual(['Regra criada antes: «GINASIO» → Lazer e cultura.']);
  expect(named('Anular regra')).toBeDefined();
});

test('without somebody to tell, there is no undo', () => {
  shown(3);
  expect(screen.queryByRole('button', { name: 'Anular regra' })).toBeNull();
});
