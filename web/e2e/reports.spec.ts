// SP-012 and SP-013 on the real program: "Relatório" and "Evolução" over a
// history with a month missing and a card that starts halfway. What is expected
// is added up here, from the rows of the files.
import type { Locator, Page } from '@playwright/test';
import { formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { inEveryLook } from './checks';
import { button, copy as columnsCopy, expect, expectResult, fileCopy, read, resultCopy, select, tabTo, test } from './importing';
import { readToken } from './harness.mjs';
import { bankExport, cardExport, inMemory } from './statement.mjs';
import { pressTab } from './keyboard';

const { report, evolution, transactions, navigation, noValue } = messages;
const CARD = 'Cartão CGD';
type Row = readonly [date: string, description: string, amount: string];

/** The checking account: nothing in December, and bills from before the card. */
const ORDER: readonly Row[] = [
  ['31-03-2026', 'TRF ORDENADO EMPRESA X', '1500.00'],
  ['30-03-2026', 'VIS PAGAMENTO CARTAO DE CREDITO', '-200.00'],
  ['20-03-2026', 'DD EDP COMERCIAL', '-61.84'],
  ['15-03-2026', 'LOJA INVENTADA', '-20.00'],
  ['14-03-2026', 'TRF DE ALGUEM', '35.00'],
  ['28-02-2026', 'TRF ORDENADO EMPRESA X', '1480.00'],
  ['20-02-2026', 'DD EDP COMERCIAL', '-1700.00'],
  ['31-01-2026', 'TRF ORDENADO EMPRESA X', '1480.00'],
  ['30-01-2026', 'VIS PAGAMENTO CARTAO DE CREDITO', '-150.00'],
  ['20-01-2026', 'COMPRA CONTINENTE MAIA', '-40.00'],
  ['20-11-2025', 'COMPRA CONTINENTE MAIA', '-50.00'],
  ['03-11-2025', 'TRF ORDENADO EMPRESA X', '1400.00'],
];
const PURCHASES: readonly Row[] = [
  ['27-03-2026', 'CAFE 33 CENTRAL', '1.30'],
  ['25-03-2026', 'COMPRA CONTINENTE MATOSINHOS', '45.10'],
  ['11-03-2026', 'CAFE 11 CENTRAL', '2.20'],
  ['08-03-2026', 'COMPRA CONTINENTE MATOSINHOS', '31.15'],
  ['21-02-2026', 'COMPRA CONTINENTE MATOSINHOS', '60.00'],
  ['20-02-2026', 'CAFE 7 CENTRAL', '3.00'],
];
const plain = (text: string | null) => (text ?? '').replaceAll('\u00a0', ' ');
const main = (page: Page) => page.getByRole('main');
const goTo = async (page: Page, name: string) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name, exact: true })).toBeVisible();
};
const month = (page: Page) => select(page, report.month).locator('option:checked');
const figure = (page: Page, label: string) =>
  main(page).locator('dt', { hasText: new RegExp(`^${label}$`) }).first().locator('xpath=..').getByRole('definition').first();
const lines = async (table: Locator) =>
  (await table.locator('tbody tr').evaluateAll((rows) => rows.map((row) => [...row.children].map((cell) => cell.textContent)))).map(
    (cells) => cells.map((cell) => plain(cell).replace(noValue.said, '')),
  );

async function importInto(page: Page, account: string | undefined, name: string, content: Uint8Array, count: number) {
  await goTo(page, navigation.entries.import);
  if (account) await select(page, fileCopy.account).selectOption(account);
  await read(page, inMemory(name, content));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, `${count} movimentos importados.`);
  await expect(page.getByRole('link', { name: resultCopy.transactions })).toBeVisible();
}
type Create = (account: { name: string; type: 'checking' | 'credit_card' }) => Promise<void>;
async function importHistory(page: Page, createAccount: Create) {
  await importInto(page, undefined, 'ordem.csv', bankExport(ORDER), ORDER.length);
  await createAccount({ name: CARD, type: 'credit_card' });
  await goTo(page, navigation.entries.transactions);
  await importInto(page, CARD, 'cartao.csv', cardExport(PURCHASES), PURCHASES.length);
}

/** Every figure of the report that is a link, with the amount it stands for. */
const figuresOf = (page: Page) =>
  main(page)
    .locator('a[href^="/movimentos"]')
    .evaluateAll((links) =>
      links.map((link) => {
        const row = link.closest('tr');
        return {
          href: link.getAttribute('href')!,
          amount: (row ? row.lastElementChild! : link).textContent,
        };
      }),
    );

test('S-007/AC-1 to AC-8, AC-12: the report of a month, and every figure followed to its movements @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await importHistory(page, createAccount);
  await goTo(page, report.title);

  // AC-1: the most recent, and the others over the one that is empty.
  await expect(month(page)).toHaveText('março de 2026');
  await expect(button(page, report.next)).toBeDisabled();
  for (const name of ['fevereiro de 2026', 'janeiro de 2026', 'novembro de 2025']) {
    await button(page, report.previous).click();
    await expect(month(page)).toHaveText(name);
    await expect(main(page).getByRole('status').filter({ hasText: `Relatório de ${name}` })).toBeAttached();
    await expect(button(page, report.previous)).toBeFocused();
  }
  await expect(button(page, report.previous)).toBeDisabled();
  await page.goBack();
  await expect(month(page)).toHaveText('janeiro de 2026');
  // The bill of January is older than the card.
  await expect(page.getByRole('region', { name: report.toKnow })).toContainText('1 pagamento do cartão');
  await page.goBack();
  await expect(month(page)).toHaveText('fevereiro de 2026');

  // AC-2: 1480,00 € in; 1700,00 € and the 63,00 € of the card out.
  await expect(figure(page, report.balance)).toHaveText(formatMoney(148_000 - 176_300));
  await select(page, report.month).selectOption({ label: 'março de 2026' });
  await expect(figure(page, report.income)).toHaveText(formatMoney(153_500));
  const spent = 6184 + 2000 + 130 + 4510 + 220 + 3115;
  await expect(figure(page, report.spending)).toHaveText(formatMoney(spent));
  await expect(figure(page, report.balance)).toHaveText(formatMoney(153_500 - spent));

  // AC-3, AC-4: largest first, and the shares add up to 100.
  const spending = page.getByRole('table', { name: report.spendingByCategory });
  const totals = (await lines(spending)).map(([, total]) => Number(total!.replace(/[ €]/g, '').replace(',', '')));
  expect(totals).toEqual([...totals].sort((one, other) => other - one));
  expect(totals.reduce((all, one) => all + one, 0)).toBe(spent);
  const shares = await spending.locator('.totals__share').allTextContents();
  expect(shares.reduce((all, share) => all + (share.startsWith('<') ? 0 : parseInt(share)), 0)).toBe(100);
  await expect(page.getByRole('table', { name: report.incomeByCategory }).locator('tbody tr')).toHaveCount(2);

  // AC-5: only the electricity is fixed.
  await expect(figure(page, report.fixed.total)).toHaveText(formatMoney(6184));
  await expect(figure(page, report.fixed.other)).toHaveText(formatMoney(spent - 6184));
  await expect(figure(page, report.fixed.share)).toHaveText('4%');
  await expect(page.getByRole('table', { name: report.fixed.categories }).locator('tbody tr')).toHaveCount(1);

  // AC-6: one place, whatever its numbers.
  const places = await lines(page.getByRole('table', { name: report.groups.heading }));
  expect(places[0]).toEqual(['COMPRA CONTINENTE MATOSINHOS', '2 movimentos', '76,25 €']);
  expect(places).toContainEqual(['CAFE CENTRAL', '2 movimentos', '3,50 €']);

  // AC-7.
  await expect(page.getByRole('region', { name: report.toKnow })).toContainText(
    '2 movimentos por categorizar: 20,00 € de saídas e 35,00 € de entradas.',
  );
  await inEveryLook(page, () => expect(spending).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });

  // AC-8, AC-12, TC-4: each figure, of all the accounts and of one.
  for (const account of [undefined, CARD]) {
    if (account) {
      await select(page, transactions.account.label).selectOption(account);
      await expect(main(page).getByRole('status').filter({ hasText: `março de 2026, ${account}` })).toBeAttached();
    }
    const address = new URL(page.url()).search;
    const figures = await figuresOf(page);
    // Five totals and, of each block, its lines: 3 to know, 4, 4, 1 and 2; of the card, two categories and two places.
    expect(figures).toHaveLength(account ? 5 + 2 + 2 : 5 + 3 + 4 + 4 + 1 + 2);
    for (const [index, { href, amount }] of figures.entries()) {
      await test.step(`${account ?? 'todas'}: ${href.replace(/[\da-f-]{36}/g, 'id')}`, async () => {
        await main(page).locator('a[href^="/movimentos"]').nth(index).click();
        await expect(page.getByRole('heading', { level: 1, name: transactions.title })).toBeVisible();
        if (/€/.test(amount)) {
          await expect(page.locator('.filter__sum')).toHaveText(`Total destes movimentos: ${amount}`);
        } else {
          // "Ver estes movimentos": both sides.
          await expect(page.locator('.filter__sum')).toHaveText(`Total destes movimentos: ${formatMoney(1500)}`);
        }
        await expect(page.getByRole('heading', { name: transactions.summary.heading })).toHaveCount(0);
        await page.getByRole('link', { name: transactions.list.toReport }).click();
        await expect(month(page)).toHaveText('março de 2026');
        expect(new URL(page.url()).searchParams.get('account_id')).toBe(new URLSearchParams(address).get('account_id'));
      });
    }
  }
});

test('SP-012 Behavior 7: a place whose import was deleted meanwhile is said to be gone, with the way back to the report', async ({
  importing: page,
  application,
}) => {
  await importInto(page, undefined, 'ordem.csv', bankExport(ORDER), ORDER.length);
  await goTo(page, report.title);
  const place = page.getByRole('table', { name: report.groups.heading }).getByRole('link', { name: 'LOJA INVENTADA' });
  await expect(place).toBeVisible();
  const headers = { Authorization: `Bearer ${readToken(application.folder)}`, Origin: application.origin };
  const { items } = (await (await page.request.get(`${application.origin}/api/imports`, { headers })).json()) as {
    items: { id: string }[];
  };
  expect((await page.request.delete(`${application.origin}/api/imports/${items[0]!.id}`, { headers })).ok()).toBe(true);
  await place.click();
  await expect(page.getByText(transactions.list.groupGone)).toBeVisible();
  await page.getByRole('link', { name: transactions.list.toReport }).click();
  await expect(page.getByText(transactions.empty)).toBeVisible();
});

test('SP-012/TC-3: the same percentages in the report and in "Movimentos", and they add up to 100', async ({ importing: page }) => {
  const thirds = ['CAFE CENTRAL', 'COMPRA CONTINENTE MAIA', 'LOJA INVENTADA'].map((text) => ['10', text, '-10.00'] as const);
  await importInto(page, undefined, 'tres.csv', bankExport([...thirds, ['09', 'IMPOSTO SELO', '-0.02']]), 4);
  const sharesIn = async (caption: string) => {
    const table = page.getByRole('table', { name: caption });
    await expect(table.locator('.totals__share')).toHaveCount(4);
    return (await table.locator('.totals__share').allTextContents()).sort();
  };
  await goTo(page, report.title);
  const inReport = await sharesIn(report.spendingByCategory);
  expect(inReport).toEqual(['33%', '33%', '34%', '<1%']);
  await goTo(page, transactions.title);
  expect(await sharesIn(transactions.summary.spendingByCategory)).toEqual(inReport);
});

/** The list and the evolution both have a "Conta": what comes next waits for the screen it means. */
async function backToEvolution(page: Page): Promise<void> {
  await page.getByRole('link', { name: transactions.list.toEvolution }).click();
  await expect(page.getByRole('heading', { level: 1, name: evolution.title, exact: true })).toBeVisible();
}

test('S-007/AC-9 to AC-12, SP-013/TC-2: the months compared, a category followed, one account @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await importHistory(page, createAccount);
  await goTo(page, evolution.title);
  const months = page.getByRole('table', { name: evolution.months, exact: true });
  const chart = page.getByRole('img', {
    name: 'Receitas e despesas por mês, de novembro de 2025 a março de 2026. Os valores estão na tabela a seguir.',
  });
  await expect(chart).toBeVisible();
  // AC-9 with a short history; AC-11 with December.
  expect(await lines(months)).toEqual([
    ['março de 2026', '1 535,00 €', '161,59 €', '1 373,41 €'],
    ['fevereiro de 2026 cartão desde 20/02', '1 480,00 €', '1 763,00 €', '-283,00 €'],
    ['janeiro de 2026 sem compras do cartão', '1 480,00 €', '40,00 €', '1 440,00 €'],
    ['dezembro de 2025 sem compras do cartão', '0,00 €', '0,00 €', '0,00 €'],
    ['novembro de 2025 desde 03/11 · sem compras do cartão', '1 400,00 €', '50,00 €', '1 350,00 €'],
  ]);
  // TC-2.
  await expect(page.getByText('Os movimentos começam em 03/11/2025: o primeiro mês pode não estar completo.')).toBeVisible();
  await expect(page.getByText(/^1 pagamento do cartão/)).toBeVisible();
  await expect(chart.getByText('Cartão desde 20/02/2026')).toBeVisible();

  // AC-10.
  await select(page, evolution.category).selectOption({ label: 'Supermercado' });
  const followed = page.getByRole('table', { name: 'Supermercado por mês' });
  await expect(followed).toBeVisible();
  expect(await lines(followed)).toEqual([
    ['março de 2026', '76,25 €', '+16,25 €', '+27%'],
    ['fevereiro de 2026 cartão desde 20/02', '60,00 €', '+20,00 €', '+50%'],
    ['janeiro de 2026 sem compras do cartão', '40,00 €', '+40,00 €', '—'],
    ['dezembro de 2025 sem compras do cartão', '0,00 €', '-50,00 €', '-100%'],
    ['novembro de 2025 desde 03/11 · sem compras do cartão', '50,00 €', '—', '—'],
  ]);
  // A window made narrower: the page is never wider than it, not even while the
  // charts are still drawn at the width they had. Seen as the window changes, without a wait.
  await page.setViewportSize({ width: 1280, height: 800 });
  await expect.poll(async () => (await chart.boundingBox())!.width).toBeGreaterThan(500);
  const narrower = page.evaluate(
    () =>
      new Promise<{ page: number; window: number; drawn: number }>((resolve) =>
        window.addEventListener(
          'resize',
          () =>
            resolve({
              page: document.documentElement.scrollWidth,
              window: window.innerWidth,
              drawn: Number(document.querySelector('.months__scale')!.getAttribute('width')),
            }),
          { once: true },
        ),
      ),
  );
  await page.evaluate(() => undefined);
  await page.setViewportSize({ width: 320, height: 800 });
  const seen = await narrower;
  // It was seen in time: the chart has not been measured again.
  expect(seen.drawn).toBeGreaterThan(500);
  expect(seen.page).toBeLessThanOrEqual(seen.window);
  await inEveryLook(page, () => expect(followed).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  await followed.getByRole('link').first().click();
  await expect(page.locator('.filter__sum')).toHaveText(`Total destes movimentos: ${formatMoney(7625)}`);
  await backToEvolution(page);
  await expect(select(page, evolution.category).locator('option:checked')).toHaveText('Supermercado');
  // Some of what has no category can be of this one: how much, and the way to it.
  await expect(page.getByText(/^Há 1 movimento por categorizar neste período \(20,00\s€\)\./)).toBeVisible();
  await page.getByRole('link', { name: evolution.seeUncategorized.one }).click();
  await expect(page.locator('.filter__sum')).toHaveText(`Total destes movimentos: ${formatMoney(2000)}`);
  await backToEvolution(page);

  // AC-12: one account goes to its own months; the way to the report keeps it.
  await select(page, transactions.account.label).selectOption(CARD);
  await expect(months.locator('tbody tr')).toHaveCount(2);
  expect(await lines(months)).toEqual([
    ['março de 2026 até 27/03', '0,00 €', '79,75 €', '-79,75 €'],
    ['fevereiro de 2026 desde 20/02', '0,00 €', '63,00 €', '-63,00 €'],
  ]);
  await expect(main(page).getByRole('status').filter({ hasText: `, ${CARD}, Supermercado` })).toBeAttached();
  await expect(page.getByText(/pagamento do cartão/)).toHaveCount(0);
  await months.getByRole('link', { name: 'fevereiro de 2026' }).click();
  await expect(figure(page, report.spending)).toHaveText(formatMoney(6300));
  await expect(select(page, transactions.account.label).locator('option:checked')).toHaveText(CARD);

  // A month that the evolution shows at zero has no report, and says so.
  await page.goto('/evolucao');
  await months.getByRole('link', { name: 'dezembro de 2025' }).click();
  await expect(page.getByText('Não há movimentos em dezembro de 2025.')).toBeVisible();
  await button(page, report.next).click();
  await expect(month(page)).toHaveText('janeiro de 2026');
  await expect(figure(page, report.balance)).toHaveText(formatMoney(144_000));

  // Whole months and no bill: nothing is said to be missing.
  await page.goto('/evolucao?from=2026-02&to=2026-03');
  await expect(months.locator('tbody tr')).toHaveCount(2);
  await expect(page.getByText(/pagamento do cartão/)).toHaveCount(0);
});

test('S-007/AC-13: both screens with the keyboard only, every control and figure in the order of reading @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await importHistory(page, createAccount);
  for (const [name, controls] of [
    [report.title, [report.month, transactions.account.label]],
    [evolution.title, [evolution.from, evolution.to, transactions.account.label, evolution.category]],
  ] as const) {
    await goTo(page, name);
    await expect(main(page).getByRole('table').first()).toBeVisible();
    await expect(main(page).locator('.skeleton')).toHaveCount(0);
    for (const control of controls) {
      await expect(select(page, control)).toHaveCount(1);
    }
    const stops = main(page).locator('a[href], button, select, summary, [tabindex="0"]');
    await main(page).focus();
    for (let index = 0; index < (await stops.count()); index += 1) {
      await pressTab(page);
      const stop = stops.nth(index);
      await expect(stop).toBeFocused();
      await expect(stop).toBeInViewport();
      const { style, width } = await stop.evaluate((element) => {
        const { outlineStyle, outlineWidth } = getComputedStyle(element);
        return { style: outlineStyle, width: parseFloat(outlineWidth) };
      });
      expect(style).toBe('solid');
      expect(width).toBeGreaterThanOrEqual(2);
    }
    // Each table has a name, and each row and column a header.
    for (const table of await main(page).getByRole('table').all()) {
      await expect(table).toHaveAccessibleName(/\p{L}/u);
      const rows = await table.locator('tbody tr').count();
      await expect(table.getByRole('rowheader')).toHaveCount(rows);
      expect(await table.getByRole('columnheader').count()).toBeGreaterThan(1);
    }
    // The bars and the marks say nothing by themselves.
    await expect(main(page).locator('svg:not([aria-hidden="true"]):not([role="img"])')).toHaveCount(0);
  }

  // A category chosen by its first letters, and a month left by its button.
  await main(page).focus();
  await tabTo(page, select(page, evolution.category));
  await page.keyboard.type('Superm');
  await expect(main(page).getByRole('status').filter({ hasText: ', Supermercado' })).toBeAttached();
  await expect(select(page, evolution.category)).toBeFocused();
  await goTo(page, report.title);
  await main(page).focus();
  await tabTo(page, button(page, report.previous));
  await page.keyboard.press('Enter');
  await expect(month(page)).toHaveText('fevereiro de 2026');
  await expect(button(page, report.previous)).toBeFocused();
});
