import { cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ReactNode } from 'react';
import { MemoryRouter } from 'react-router';
import { afterEach, expect, test, vi } from 'vitest';
import type { ImportPreview } from '../../api/client';
import { messages } from '../../messages';
import { ColumnsStep } from './ColumnsStep';

// A button that lost its `disabled`: the application must still be told what
// the person confirmed, so that its own refusal protects her (ADR 0016).
vi.mock('../../components/Button', () => ({
  Button: ({ children, onClick }: { children: ReactNode; onClick: () => void }) => (
    <button type="button" onClick={onClick}>
      {children}
    </button>
  ),
}));

const copy = messages.import.columns;
const PREVIEW: ImportPreview = {
  file_kind: 'csv',
  header_row: 1,
  header_candidates: [],
  readable_row_count: 1,
  columns: ['Data', 'Descrição', 'Montante'],
  sample_rows: [['05-03-2026', 'LOJA INVENTADA', '1.00']],
  ignored_line_count: 0,
  layout_changed: false,
  sign_undecided: false,
  mostly_money_in: true,
  proposed_mapping: {
    header_row: 1,
    date_column: 'Data',
    description_column: 'Descrição',
    amount_mode: 'signed',
    amount_column: 'Montante',
    positive_is_spending: false,
  },
  interpreted_rows: [
    { row_number: 2, movement_date: '2026-03-05', description: 'LOJA INVENTADA', amount_cents: 100, direction: 'in' },
  ],
};

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

test('SP-004/TC-4: what is sent as confirmed is what she confirmed, not what the file needs', async () => {
  const sent: (FormDataEntryValue | null)[] = [];
  vi.stubGlobal('fetch', async (_address: string, options: RequestInit) => {
    const confirmed = (options.body as FormData).get('money_in_confirmed');
    sent.push(confirmed);
    return confirmed === 'true'
      ? new Response('{}', { status: 201 })
      : new Response(JSON.stringify({ code: 'money_in_unconfirmed' }), { status: 409 });
  });
  const imported = vi.fn();
  render(
    <MemoryRouter>
      <ColumnsStep
        statement={{ accountId: '1', file: new File(['x'], 'extrato.csv') }}
        account={{ name: 'Conta', type: 'checking' }}
        preview={PREVIEW}
        onImporting={() => {}}
        onImported={imported}
      />
    </MemoryRouter>,
  );
  await userEvent.click(screen.getByRole('button', { name: copy.submit }));
  expect(sent).toEqual([null]);
  expect(imported).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole('checkbox', { name: messages.import.moneyIn.confirm }));
  await userEvent.click(screen.getByRole('button', { name: copy.submit }));
  expect(sent).toEqual([null, 'true']);
  expect(imported).toHaveBeenCalledTimes(1);
});
