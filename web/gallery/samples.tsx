// Compositions of the real components with invented data, to judge the whole.
import { useRef, useState, type FormEvent } from 'react';
import { Amount, type Direction } from '../src/components/Amount';
import { Button, ButtonLink } from '../src/components/Button';
import { Category } from '../src/components/Category';
import { SelectField, TextField } from '../src/components/Field';
import { Figures } from '../src/components/Figures';
import { navigation } from '../src/components/navigation';
import { Page, Welcome } from '../src/components/Page';
import { Panel } from '../src/components/Panel';
import { Shell } from '../src/components/Shell';
import { Table } from '../src/components/Table';
import { messages } from '../src/messages';

/** The navigation as it will be once every screen exists. */
export const wholeNavigation = navigation.map((group) => ({
  ...group,
  entries: group.entries.map((entry) => ({ ...entry, ready: true })),
}));

export function FirstRunSample() {
  const copy = messages.firstRun;
  const field = useRef<HTMLInputElement>(null);
  const [name, setName] = useState('');
  const [error, setError] = useState<string>();
  function submit(event: FormEvent) {
    event.preventDefault();
    const missing = name.trim() === '';
    setError(missing ? copy.nameMissing : undefined);
    if (missing) field.current?.focus();
  }
  return (
    <Shell>
      <Welcome heading={copy.title}>
        <p>{copy.lede}</p>
        <form className="form" noValidate onSubmit={submit}>
          <TextField
            ref={field}
            label={copy.name}
            hint={copy.nameHint}
            error={error}
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
          <div className="fact">
            <span className="fact__label">{copy.type}</span>
            <span>{messages.accounts.types.checking}</span>
          </div>
          <Button type="submit" variant="primary">
            {copy.submit}
          </Button>
        </form>
      </Welcome>
    </Shell>
  );
}

const ACCOUNTS = [
  { id: 1, name: 'Conta à ordem CGD', type: 'checking', transactions: '248' },
  { id: 2, name: 'Cartão Millennium', type: 'credit_card', transactions: '1 036' },
] as const;

export function AccountsSample() {
  const copy = messages.accounts;
  return (
    <Shell>
      <Page
        heading={copy.title}
        actions={
          <ButtonLink to="/importar" icon="upload">
            Importar ficheiro
          </ButtonLink>
        }
      >
        <Panel>
          <Table
            caption={copy.title}
            captionHidden
            rows={ACCOUNTS}
            rowKey={({ id }) => id}
            columns={[
              { key: 'name', header: copy.name, rowHeader: true, cell: (row) => row.name },
              { key: 'type', header: copy.type, cell: (row) => copy.types[row.type] },
              { key: 'count', header: copy.transactions, align: 'end', cell: (row) => row.transactions },
            ]}
          />
        </Panel>
      </Page>
    </Shell>
  );
}

type Kind = Parameters<typeof Category>[0]['kind'];
type Sample = readonly [
  date: string,
  description: string,
  amount: string,
  direction: Direction,
  category: string,
  kind: Kind,
];
export const TRANSACTIONS: readonly Sample[] = [
  ['30/03/2026', 'TRF ORDENADO EMPRESA X', '1 500,00 €', 'in', 'Salário', 'income'],
  ['28/03/2026', 'COMPRA CONTINENTE MATOSINHOS', '-45,10 €', 'out', 'Supermercado', 'spending'],
  ['27/03/2026', 'DD EDP COMERCIAL', '-61,84 €', 'out', 'Contas da casa', 'spending'],
  ['25/03/2026', 'PAGAMENTO CARTAO CREDITO', '-300,00 €', 'out', 'Pagamento do cartão de crédito', 'internal_transfer'],
  ['22/03/2026', 'TRF MB WAY P/ NOME INVENTADO', '-12,50 €', 'out', 'Por categorizar', 'uncategorized'],
  ['20/03/2026', 'CAFE CENTRAL', '-1,20 €', 'out', 'Restauração', 'spending'],
  ['18/03/2026', 'REEMBOLSO LOJA INVENTADA', '20,00 €', 'in', 'Reembolsos', 'income'],
  ['02/03/2026', 'CONDOMINIO EDIFICIO SOL', '-1 038,75 €', 'out', 'Habitação', 'spending'],
];

export const NBSP = (text: string) => text.replaceAll(' ', '\u00a0');

export function TransactionsTable({ caption = 'Lista de movimentos', loading = false }) {
  return (
    <Table
      caption={caption}
      rows={TRANSACTIONS}
      loading={loading}
      rowKey={([date, description]) => date + description}
      columns={[
        { key: 'date', header: 'Data', align: 'fit', cell: ([date]) => date },
        { key: 'description', header: 'Descrição', rowHeader: true, cell: (row) => row[1] },
        { key: 'category', header: 'Categoria', cell: (row) => <Category name={row[4]} kind={row[5]} /> },
        {
          key: 'amount',
          header: 'Montante',
          align: 'end',
          cell: (row) => <Amount text={NBSP(row[2])} direction={row[3]} />,
        },
      ]}
    />
  );
}

export function TransactionsSample() {
  return (
    <Shell navigation={wholeNavigation}>
      <Page
        heading="Movimentos"
        lede="março de 2026 · Todas as contas"
        actions={
          <ButtonLink to="/importar" icon="upload">
            Importar ficheiro
          </ButtonLink>
        }
      >
        <Figures
          figures={[
            { label: 'Saldo', value: NBSP('360,61 €'), note: 'Sem contar transferências internas', featured: true },
            { label: 'Total de receitas', value: NBSP('1 520,00 €'), direction: 'in' },
            { label: 'Total de despesas', value: NBSP('1 159,39 €'), direction: 'out' },
          ]}
        />
        <Panel>
          <div className="gallery__grid">
            <SelectField label="Conta" defaultValue="all">
              <option value="all">Todas as contas</option>
            </SelectField>
            <SelectField label="Mês" defaultValue="2026-03">
              <option value="2026-03">março de 2026</option>
            </SelectField>
          </div>
          <TransactionsTable />
        </Panel>
      </Page>
    </Shell>
  );
}
