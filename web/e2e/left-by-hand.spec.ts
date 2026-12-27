// SP-008 Behavior 5 on the real program: what a rule lets go, and what stays
// where it had put it because she chose it by hand.
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { inEveryLook } from './checks';
import { button, tabTo, test } from './importing';
import {
  categoryOf,
  chosen,
  importAndShow,
  LEISURE,
  notice,
  rows,
  ruleText,
  UNCATEGORIZED,
  wide,
  type Row,
} from './movements';
import { expect } from './test';

const { rules: copy } = messages;
const HEALTH = 'Saúde';
const GYM: readonly Row[] = [
  ['30', 'COMPRA 4821 GINASIO FITUP PORTO', '-29.90'],
  ['15', 'COMPRA 1234 GINASIO FITUP PORTO', '-31.00'],
  ['12', 'COMPRA 5555 GINASIO FITUP PORTO', '-31.00'],
  ['10', 'COMPRA 6666 GINASIO FITUP GAIA', '-31.00'],
];
const [FIRST, SECOND, THIRD, GAIA] = GYM.map(([, description]) => description) as [string, string, string, string];
const SEE = `Ver os movimentos de «${HEALTH}»`;

const openRules = async (page: Page) => {
  await page.getByRole('navigation').getByRole('link', { name: copy.title, exact: true }).click();
  await expect(button(page, 'Alterar a regra «GINASIO FITUP»')).toBeVisible();
};
/** A wrong rule, made from the first movement: it takes the other three. */
const teachWrong = async (page: Page) => {
  await importAndShow(page, 'marco.csv', GYM);
  await categoryOf(page, FIRST).selectOption(HEALTH);
  await expect(ruleText(page)).toBeFocused();
  await ruleText(page).fill('GINASIO FITUP');
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('criada. 3 movimentos foram alterados.');
};

test('SP-008/TC-1, TC-2: a rule changed says how many leave it, and which one stays by hand where it was @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(90_000);
  await teachWrong(page);
  await openRules(page);
  const change = button(page, 'Alterar a regra «GINASIO FITUP»');
  const form = page.getByRole('dialog', { name: copy.form.change });

  // Narrower: one leaves, and the one she chose is still where the rule puts it.
  await change.click();
  await page.keyboard.type(' PORTO');
  await expect(form.getByRole('status')).toContainText('1 movimento deixa esta regra.');
  await expect(form.getByRole('status')).toContainText('2 ficam na categoria «Saúde».');
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('guardada. 1 movimento foi alterado.');
  await expect(notice(page).getByRole('link')).toHaveCount(0);

  // Wider again: it only takes more, and there is nothing to say.
  await button(page, 'Alterar a regra «GINASIO FITUP PORTO»').click();
  await form.getByRole('textbox').fill('GINASIO FITUP');
  await expect(form.getByRole('status')).toContainText('3 ficam na categoria «Saúde».');
  await expect(form.getByRole('status')).not.toContainText(/deixam? esta regra/);
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('«GINASIO FITUP» → Saúde guardada. 1 movimento foi alterado.');
  await expect(notice(page).getByRole('link')).toHaveCount(0);

  // Another category: the movement the wrong rule began with does not go with the others.
  await change.click();
  await form.getByRole('combobox').selectOption(LEISURE);
  await button(page, copy.form.submit).click();
  await expect(notice(page)).toContainText('guardada. 3 movimentos foram alterados.');
  await expect(notice(page)).toContainText('1 movimento que escolheu à mão continua em «Saúde».');
  await expect(notice(page).getByRole('listitem')).toHaveText([FIRST]);
  await inEveryLook(page, () => expect(notice(page).getByRole('link', { name: SEE })).toBeInViewport());
  await wide(page);
  // The message is between the search and the list.
  await page.getByRole('searchbox').focus();
  await tabTo(page, notice(page).getByRole('link', { name: SEE }));
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/\/movimentos\?category_id=/);
  await expect(rows(page)).toHaveCount(1);
  await expect(chosen(page, FIRST)).toHaveText(HEALTH);
});

test('SP-008/TC-2: a rule deleted, and one undone at once, say what stays, each movement once @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(90_000);
  await teachWrong(page);
  await openRules(page);
  await button(page, 'Eliminar a regra «GINASIO FITUP»').click();
  await expect(page.getByRole('alertdialog').getByRole('status')).toHaveText('Neste momento decide 3 movimentos.');
  await button(page, copy.deletion.submit).click();
  await expect(notice(page)).toContainText('eliminada. 3 movimentos foram alterados.');
  await expect(notice(page)).toContainText('1 movimento que escolheu à mão continua em «Saúde».');
  await notice(page).getByRole('link', { name: SEE }).click();
  await expect(rows(page)).toHaveCount(1);
  await page.getByRole('link', { name: messages.transactions.list.showAll }).click();
  await expect(rows(page)).toHaveCount(GYM.length);

  // Another one by hand, and then a rule from it: the first was there before.
  await categoryOf(page, SECOND).selectOption(HEALTH);
  await expect(ruleText(page)).toBeFocused();
  await ruleText(page).fill('GINASIO FITUP');
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('criada. 2 movimentos foram alterados.');
  await button(page, copy.created.undo).click();
  await expect(notice(page)).toContainText('anulada. 2 movimentos foram alterados.');
  await expect(notice(page)).toContainText(`O movimento que corrigiu, «${SECOND}», mantém a categoria que escolheu`);
  await expect(notice(page)).toContainText('Mais 1 movimento que escolheu à mão continua em «Saúde».');
  await expect(notice(page).getByRole('listitem')).toHaveText([FIRST]);
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);
  await button(page, copy.created.giveBack).click();
  await expect(notice(page)).toContainText(`O movimento «${SECOND}» voltou a «${UNCATEGORIZED}».`);
  await expect(notice(page)).toContainText('Mais 1 movimento que escolheu à mão continua em «Saúde».');
  await expect(chosen(page, FIRST)).toHaveText(HEALTH);
  await expect(chosen(page, THIRD)).toHaveText(UNCATEGORIZED);
  await expect(chosen(page, GAIA)).toHaveText(UNCATEGORIZED);
});
