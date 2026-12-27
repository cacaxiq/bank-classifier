import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import { MissingPurchases } from './MissingPurchases';

afterEach(cleanup);

const CARD = {
  card_account_id: 'c',
  card_account_name: 'Cartão <i>B</i>',
  card_first_movement_date: '2026-03-04',
};
const texts = (payments: Parameters<typeof MissingPurchases>[0]['payments']) =>
  [...render(<MissingPurchases payments={payments} />).container.querySelectorAll('p')].map(({ textContent }) =>
    textContent.replaceAll('\u00a0', ' '),
  );

test.each([
  [1, '1 pagamento do cartão (330,00 €) é de antes de 04/03/2026: faltam as compras que pagou.'],
  [2, '2 pagamentos do cartão (330,00 €) são de antes de 04/03/2026: faltam as compras desses meses.'],
])('SP-019 Behavior 6: %i, when it is sure which card they are of', (transaction_count, text) => {
  expect(texts({ ...CARD, transaction_count, total_cents: 33_000 })).toEqual([
    text,
    'O primeiro movimento de «Cartão <i>B</i>» é de 04/03/2026. Sem as compras anteriores, as despesas dessa altura parecem mais baixas do que foram. Para as completar, importe um extrato mais antigo do cartão.',
  ]);
  expect(document.querySelector('bdi')!.textContent).toBe(CARD.card_account_name);
  // One sentence is in sight; the rest is there when she asks.
  expect(screen.getByText('Porquê?').closest('details')!.open).toBe(false);
});

test.each([
  [1, '1 pagamento do cartão (330,00 €) não está nos extratos de cartão que importou: podem faltar compras.'],
  [2, '2 pagamentos do cartão (330,00 €) não estão nos extratos de cartão que importou: podem faltar compras.'],
])('SP-019/TC-6: %i, without naming a card when it is not sure', (transaction_count, text) => {
  expect(texts({ transaction_count, total_cents: 33_000 })).toEqual([
    text,
    'Sem essas compras, as despesas dessa altura parecem mais baixas do que foram. Importe os extratos de cartão que faltam ou, se o cartão ainda não existe aqui, crie-o em «Contas».',
  ]);
});

test('SP-019/TC-6: without such payments there is no note', () => {
  expect(texts(undefined)).toEqual([]);
});
