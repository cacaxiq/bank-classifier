// SP-014 on the real program: where the data is, an account deleted with
// everything it had, and all the data deleted, back to the first run.
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { inEveryLook } from './checks';
import {
  button,
  copy as columnsCopy,
  expect,
  expectResult,
  fileCopy,
  read,
  select,
  step,
  tabTo,
  test,
} from './importing';
import { readToken } from './harness.mjs';
import { categoryOf, count, importAndShow, LEISURE, rows, ruleText, wide, type Row } from './movements';
import { bankExport, cardExport, CARD_MOVEMENTS, inMemory } from './statement.mjs';

const { settings, accounts, history, rules, transactions, navigation, firstRun, report } = messages;
const { deletion } = settings;
const CHECKING = 'Conta à ordem CGD';
const CARD = 'Cartão CGD';
const FILE: readonly Row[] = [
  ['16', 'COMPRA 4821 GINASIO INVENTADO', '-29.90'],
  ['12', 'COMPRA CONTINENTE MATOSINHOS', '-45.10'],
  ['02', 'COMPRA 0000 LOJA INVENTADA', '-59.90'],
];

const goTo = async (page: Page, name: string, title = name) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: title, exact: true })).toBeVisible();
};
const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name, exact: true });
const accountNames = (page: Page) => page.getByRole('table', { name: accounts.title }).getByRole('rowheader');
const deletionOf = (page: Page, account: string) => button(page, accounts.deleteOf.replace('{name}', account));
const question = (page: Page, account: string) =>
  page.getByRole('alertdialog', { name: accounts.deletion.title.replace('{name}', account) });
const word = (page: Page) => page.getByRole('textbox', { name: 'Para confirmar, escreva ELIMINAR' });
const deleteAll = (page: Page) => button(page, deletion.submit);
/** The requests that change something, by their method and address. */
function changesOf(page: Page) {
  const changes: string[] = [];
  page.on('request', (request) => {
    if (request.method() !== 'GET') changes.push(`${request.method()} ${new URL(request.url()).pathname}`);
  });
  return changes;
}

test('S-008/AC-8: an account deleted with its movements, imports and mapping; the other one stays whole @a11y', async ({
  importing: page,
  createAccount,
}) => {
  test.setTimeout(120_000);
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  await select(page, fileCopy.account).selectOption(CHECKING);
  await read(page, inMemory('ordem.csv', bankExport(FILE)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, '3 movimentos importados.');
  await goTo(page, navigation.entries.import);
  await select(page, fileCopy.account).selectOption(CARD);
  await read(page, inMemory('cartao.csv', cardExport()));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, `${CARD_MOVEMENTS.length} movimentos importados.`);

  // The question says how many, and cancelling changes nothing.
  await goTo(page, accounts.title);
  const changes = changesOf(page);
  await deletionOf(page, CARD).focus();
  await page.keyboard.press('Enter');
  const asked = question(page, CARD);
  await expect(asked).toContainText('Serão removidos 5 movimentos, as suas importações e o mapeamento guardado.');
  await expect(button(page, messages.dialog.cancel)).toBeFocused();
  await inEveryLook(page, () => expect(asked).toBeVisible());
  await wide(page);
  await page.keyboard.press('Escape');
  await expect(asked).toHaveCount(0);
  await expect(deletionOf(page, CARD)).toBeFocused();
  await expect(accountNames(page)).toHaveText([CARD, CHECKING]);
  expect(changes).toEqual([]);

  await page.keyboard.press('Enter');
  await expect(asked).toContainText('5 movimentos');
  await tabTo(page, button(page, accounts.deletion.submit));
  await page.keyboard.press('Enter');
  const done = page.getByRole('status').filter({ hasText: 'Conta eliminada. 5 movimentos removidos.' });
  await expect(done).toBeVisible();
  await expect(accountNames(page)).toHaveText([CHECKING]);
  await expect(page.getByRole('main')).toBeFocused();
  await inEveryLook(page, () => expect(done).toBeVisible());
  await wide(page);

  // Nothing of it is left anywhere, and what is of the other is.
  await goTo(page, navigation.entries.history, history.title);
  await expect(page.getByText('ordem.csv')).toBeVisible();
  await expect(page.getByText('cartao.csv')).toHaveCount(0);
  await goTo(page, transactions.title);
  await expect(count(page, '3 movimentos')).toBeVisible();
  await expect(rows(page).getByRole('rowheader')).toHaveText(FILE.map(([, description]) => description));

  // The last one: back to the first run, which says so.
  await goTo(page, accounts.title);
  await deletionOf(page, CHECKING).click();
  await expect(question(page, CHECKING)).toContainText('Serão removidos 3 movimentos');
  await button(page, accounts.deletion.submit).click();
  await expect(heading(page, firstRun.title)).toBeVisible();
  await expect(page.getByText('Conta eliminada. 3 movimentos removidos.')).toBeVisible();
  await expect(page.getByRole('main')).toBeFocused();
});

test('S-008/AC-4, AC-5, AC-7: where the data is; the word typed; everything deleted, back to the first run @a11y', async ({
  importing: page,
  application,
}) => {
  test.setTimeout(120_000);
  const headers = { Authorization: `Bearer ${readToken(application.folder)}`, Origin: application.origin };
  /** The categories and the rules, as they came: the identifiers can be others. */
  const starting = async () => {
    const answer = async (address: string) => (await page.request.get(`${application.origin}/api${address}`, { headers })).json();
    const categories = (await answer('/categories')) as { name: string; kind: string }[];
    const { items } = (await answer('/rules?limit=200&offset=0')) as { items: { text: string; category_name: string }[] };
    return {
      categories: categories.map(({ name, kind }) => `${name}: ${kind}`),
      rules: items.map(({ text, category_name }) => `${text}: ${category_name}`),
    };
  };
  const before = await starting();
  await importAndShow(page, 'ordem.csv', FILE);
  await categoryOf(page, 'COMPRA 4821 GINASIO INVENTADO').selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('.notice')).toBeVisible();
  expect(await starting()).not.toEqual(before);

  // AC-7. The folder of this test is its own, and nobody else can read it.
  await goTo(page, settings.title);
  // The system can write the folders above it in another way.
  await expect(page.locator('.location bdi')).toContainText(application.folder.split(/[\\/]/).at(-1)!);
  await expect(page.getByText(settings.location.backup)).toBeVisible();
  await expect(page.getByText(settings.location.readable)).toHaveCount(0);

  // AC-4: what goes, what stays, and nothing before the word.
  await expect(page.getByRole('list', { name: deletion.goes }).getByRole('listitem')).toHaveText([...deletion.going]);
  await expect(page.getByRole('list', { name: deletion.stays }).getByRole('listitem')).toHaveText([...deletion.staying]);
  const changes = changesOf(page);
  await expect(deleteAll(page)).toBeDisabled();
  await inEveryLook(page, () => expect(deleteAll(page)).toBeDisabled());
  await wide(page);
  await page.getByRole('main').focus();
  await tabTo(page, word(page));
  await page.keyboard.type('eliminar');
  await expect(word(page)).toHaveValue('eliminar');
  await expect(deleteAll(page)).toBeDisabled();
  await word(page).fill('');
  await page.keyboard.type('ELIMINAR');
  await expect(deleteAll(page)).toBeEnabled();
  await expect(page.getByRole('status').filter({ hasText: deletion.ready })).toBeAttached();
  // Enter in the field is not the button.
  await page.keyboard.press('Enter');
  await inEveryLook(page, () => expect(deleteAll(page)).toBeEnabled());
  await wide(page);
  expect(changes).toEqual([]);

  // AC-5: by keyboard, on purpose.
  await tabTo(page, deleteAll(page));
  await page.keyboard.press('Enter');
  await expect(heading(page, firstRun.title)).toBeVisible();
  expect(changes).toEqual(['POST /api/data/deletion']);
  await expect(page.getByText('Todos os dados foram eliminados.')).toBeVisible();
  await expect(page.getByRole('main')).toBeFocused();
  // SP-021/TC-7: what another page still shows is not there any more.
  await inEveryLook(page, () => expect(page.getByText(deletion.otherPages)).toBeVisible());
  await wide(page);
  // Said once: the page loaded again is a first run like any other.
  await page.reload();
  await expect(heading(page, firstRun.title)).toBeVisible();
  await expect(page.getByText(deletion.done)).toHaveCount(0);
  await expect(page.getByText(deletion.otherPages)).toHaveCount(0);
  expect(await starting()).toEqual(before);
  await goTo(page, navigation.entries.history, history.title);
  await expect(page.getByText(history.empty)).toBeVisible();
  await goTo(page, report.title);
  await expect(page.getByText(transactions.empty)).toBeVisible();
  await goTo(page, rules.title);
  await expect(page.getByText('GINASIO INVENTADO')).toHaveCount(0);

  // And she can begin again, with the same name and the same file.
  await page.getByRole('link', { name: messages.product.name }).click();
  await page.getByRole('textbox', { name: accounts.form.name }).fill(CHECKING);
  await button(page, accounts.form.submit).click();
  await expect(accountNames(page)).toHaveText([CHECKING]);
  await goTo(page, navigation.entries.import);
  await read(page, inMemory('ordem.csv', bankExport(FILE)));
  // The columns are asked again: nothing was remembered.
  await expect(step(page, columnsCopy.heading)).toBeFocused();
  await button(page, columnsCopy.submit).click();
  await expectResult(page, '3 movimentos importados.');
});

test('the last account deleted from the start, or already gone there: the focus is on the main region', async ({
  page,
  application,
  createAccount,
  startupAddress,
}) => {
  await createAccount({ name: CHECKING, type: 'checking' });
  await page.goto(startupAddress);
  await deletionOf(page, CHECKING).click();
  await button(page, accounts.deletion.submit).click();
  await expect(page.getByText(accounts.deletion.doneNothing)).toBeVisible();
  await expect(page.getByRole('main')).toBeFocused();

  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  await expect(accountNames(page)).toHaveText([CARD]);
  const headers = { Authorization: `Bearer ${readToken(application.folder)}`, Origin: application.origin };
  const [{ id }] = (await (await page.request.get(`${application.origin}/api/accounts`, { headers })).json()) as [{ id: string }];
  expect((await page.request.delete(`${application.origin}/api/accounts/${id}`, { headers })).ok()).toBe(true);
  await deletionOf(page, CARD).click();
  await expect(heading(page, firstRun.title)).toBeVisible();
  await expect(page.getByRole('main')).toBeFocused();
});

test('SP-021/TC-7: everything deleted in one window, which asks to close the others: the other one goes to the first run with its next answer', async ({
  importing: page,
  context,
  startupAddress,
}) => {
  await importAndShow(page, 'ordem.csv', FILE);
  const other = await context.newPage();
  await other.goto(startupAddress);
  await expect(categoryOf(other, 'COMPRA CONTINENTE MATOSINHOS')).toBeVisible();
  await goTo(page, settings.title);
  await word(page).fill(deletion.word);
  await deleteAll(page).click();
  await expect(page.getByText(deletion.done)).toBeVisible();
  await expect(page.getByText(deletion.otherPages)).toBeVisible();
  await expect(categoryOf(other, 'COMPRA CONTINENTE MATOSINHOS')).toBeVisible();
  await categoryOf(other, 'COMPRA CONTINENTE MATOSINHOS').selectOption(LEISURE);
  await expect(heading(other, firstRun.title)).toBeVisible();
  await expect(other.getByText('COMPRA CONTINENTE MATOSINHOS')).toHaveCount(0);
  await expect(other.getByRole('main')).toBeFocused();
});
