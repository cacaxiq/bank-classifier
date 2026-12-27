// Every base component in every state. Invented data only.
import { useState, type ComponentProps } from 'react';
import { Amount } from '../src/components/Amount';
import { Azulejo } from '../src/components/Azulejo';
import { Button, ButtonLink, IconButton } from '../src/components/Button';
import { Category } from '../src/components/Category';
import { CategoryTotals } from '../src/components/CategoryTotals';
import { ConfirmDialog, Dialog } from '../src/components/Dialog';
import { CheckboxField, ChoiceField, FileField, SelectField, TextField } from '../src/components/Field';
import { Figures } from '../src/components/Figures';
import { Message } from '../src/components/Message';
import { Pages } from '../src/components/Pages';
import { EmptyState, Panel } from '../src/components/Panel';
import { Table } from '../src/components/Table';
import { messages } from '../src/messages';
import { NBSP, TransactionsTable } from './samples';

const VARIANTS = ['primary', 'secondary', 'quiet', 'danger'] as const;
const COLOURS = [
  'background', 'surface', 'surface-sunken', 'surface-hover', 'border', 'border-control', 'text',
  'text-muted', 'primary', 'primary-soft', 'money-in', 'warning', 'danger', 'focus', 'hero',
  'tile-sun', 'chart-1', 'chart-2', 'chart-3',
];

const RAW_FILE = [
  ['05-03-2026', '05-03-2026', 'COMPRA 4821 GINASIO INVENTADO', '-29.90', 'Débito', '1204.33'],
  ['04-03-2026', '04-03-2026', 'TRF ORDENADO EMPRESA X', '1500.00', 'Crédito', '1234.23'],
];

const LONG_NAME = 'Movimentos_da_conta_à_ordem_de_01-01-2026_a_31-03-2026_exportado_de_novo (2).csv';
const file = (name: string, size: number) => new File([new Uint8Array(size)], name);

function ChosenFile({
  initial,
  ...field
}: Omit<ComponentProps<typeof FileField>, 'file' | 'onChoose'> & { initial?: File }) {
  const [chosen, setChosen] = useState(initial);
  return <FileField {...field} file={chosen} onChoose={setChosen} />;
}

const DIRECTIONS = [
  { value: 'in', label: 'Entradas' },
  { value: 'out', label: 'Saídas' },
  { value: 'both', label: 'Ambas' },
] as const;
function ChoiceSample({ label, disabled }: { label: string; disabled?: boolean }) {
  const [value, setValue] = useState<(typeof DIRECTIONS)[number]['value']>('out');
  return <ChoiceField label={label} options={DIRECTIONS} value={value} disabled={disabled} onChoose={setValue} />;
}

function PagesSample() {
  const [offset, setOffset] = useState(50);
  return <Pages offset={offset} limit={50} total={412} onChange={setOffset} />;
}

export function Components() {
  const [dialog, setDialog] = useState<'confirm' | 'busy' | 'failed' | 'form' | null>(null);
  const close = () => setDialog(null);
  return (
    <main className="gallery">
      <h1>Sistema visual</h1>
      <nav className="gallery__views" aria-label="Composições">
        <a href="?view=first-run">Primeira utilização</a>
        <a href="?view=accounts">Contas</a>
        <a href="?view=import-file">Importar: ficheiro</a>
        <a href="?view=import-columns">Importar: colunas</a>
        <a href="?view=import-unknown">Importar: colunas por indicar</a>
        <a href="?view=import-money-in">Importar: quase só entradas</a>
        <a href="?view=import-two-columns">Importar: débito e crédito</a>
        <a href="?view=import-two-columns-swapped">Importar: débito e crédito trocados</a>
        <a href="?view=import-two-columns-remembered">Importar: débito e crédito guardados</a>
        <a href="?view=import-left-out">Importar: outras folhas e linhas de fora</a>
        <a href="?view=import-nothing-readable">Importar: nenhuma linha lida</a>
        <a href="?view=import-nothing-readable-remembered">Importar: nenhuma linha lida com o guardado</a>
        <a href="?view=import-result">Importar: resultado</a>
        <a href="?view=import-nothing-new">Importar: nada de novo</a>
        <a href="?view=transactions">Movimentos</a>
        <a href="?view=transactions-year">Movimentos: um ano</a>
        <a href="?view=transactions-uncategorized">Movimentos: por categorizar</a>
        <a href="?view=transactions-empty">Movimentos: nenhum</a>
        <a href="?view=transactions-loading">Movimentos: a carregar</a>
        <a href="?view=transactions-failed">Movimentos: falha de página</a>
        <a href="?view=transactions-corrected">Movimentos: corrigidos</a>
        <a href="?view=transactions-earlier-rule">Movimentos: regra criada antes</a>
        <a href="?view=transactions-undo">Movimentos: regra por anular</a>
        <a href="?view=transactions-not-saved">Movimentos: categoria por guardar</a>
        <a href="?view=transactions-nothing-yet">Movimentos: regra para depois</a>
        <a href="?view=transactions-held-back">Movimentos: regra mais antiga</a>
        <a href="?view=transactions-filtered">Movimentos: só uma categoria</a>
        <a href="?view=transactions-all-categorized">Movimentos: tudo com categoria</a>
        <a href="?view=rule">Regra: proposta</a>
        <a href="?view=rule-held-back">Regra: outra mais antiga</a>
        <a href="?view=rule-alone">Regra: sem outros movimentos</a>
        <a href="?view=rule-short">Regra: texto curto</a>
        <a href="?view=rule-long">Regra: texto comprido</a>
        <a href="?view=rules">Regras</a>
        <a href="?view=rules-none-own">Regras: nenhuma própria</a>
        <a href="?view=rules-many">Regras: muitas</a>
        <a href="?view=rules-none">Regras: nenhuma</a>
        <a href="?view=rules-held-back">Regras: outra mais antiga</a>
        <a href="?view=rules-refused">Regras: nada se guarda</a>
        <a href="?view=rules-loading">Regras: a carregar</a>
        <a href="?view=rules-failed">Regras: falha de leitura</a>
        <a href="?view=history">Histórico</a>
        <a href="?view=history-many">Histórico: duas páginas</a>
        <a href="?view=history-none">Histórico: nenhuma importação</a>
        <a href="?view=history-refused">Histórico: nada se elimina</a>
        <a href="?view=history-loading">Histórico: a carregar</a>
        <a href="?view=history-failed">Histórico: falha de leitura</a>
        <a href="?theme=light">Tema claro</a>
        <a href="?theme=dark">Tema escuro</a>
      </nav>

      <Panel heading="Cores">
        <div className="gallery__swatches">
          {COLOURS.map((name) => (
            <div key={name}>
              <span className="gallery__swatch" style={{ background: `var(--color-${name})` }} />
              {name}
            </div>
          ))}
        </div>
      </Panel>

      <Panel heading="Azulejos">
        <div className="gallery__wall">
          <Azulejo columns={18} rows={4} />
        </div>
      </Panel>

      <Panel heading="Botões">
        {VARIANTS.map((variant) => (
          <div className="gallery__row" key={variant}>
            <Button variant={variant}>Guardar alterações</Button>
            <Button variant={variant} icon="plus">
              Criar regra
            </Button>
            <Button variant={variant} busy busyLabel="A guardar…">
              Guardar alterações
            </Button>
            <Button variant={variant} disabled>
              Indisponível
            </Button>
          </div>
        ))}
        <div className="gallery__row">
          <ButtonLink to="/importar" icon="upload">
            Importar ficheiro
          </ButtonLink>
          <ButtonLink to="/regras" variant="secondary">
            Ver regras
          </ButtonLink>
          <IconButton icon="close" label="Fechar" onClick={() => {}} />
        </div>
      </Panel>

      <Panel heading="Campos">
        <div className="gallery__grid">
          <TextField label="Nome da conta" hint={messages.accounts.form.nameHint.checking} />
          <TextField label="Nome preenchido" defaultValue="Conta à ordem CGD" />
          <TextField label="Nome com erro" error={messages.accounts.form.nameMissing} />
          <TextField label="Nome bloqueado" defaultValue="Conta à ordem" disabled />
          <SelectField label="Coluna da data" hint="Escolha a coluna do ficheiro.">
            <option>Data lançamento</option>
            <option>Data valor</option>
          </SelectField>
          <SelectField label="Coluna do montante" error="Escolha três colunas diferentes.">
            <option>Montante</option>
          </SelectField>
          <SelectField label="Conta bloqueada" disabled>
            <option>Conta à ordem CGD</option>
          </SelectField>
          <ChosenFile label="Ficheiro por escolher" hint={messages.import.file.hint} />
          <ChosenFile label="Ficheiro escolhido" initial={file('extrato.csv', 38_500)} />
          <ChosenFile label="Ficheiro com nome comprido" initial={file(LONG_NAME, 1_300_000)} />
          <ChosenFile
            label="Ficheiro com erro"
            initial={file('fotografia.csv', 0)}
            error={messages.import.problems.file_not_readable}
          />
          <ChosenFile label="Ficheiro bloqueado" initial={file('extrato.csv', 38_500)} disabled />
          <CheckboxField label={messages.import.moneyIn.confirm} />
          <CheckboxField label="Confirmado" defaultChecked />
          <CheckboxField label="Confirmação bloqueada" disabled />
          <ChoiceSample label="Aplica-se a" />
          <ChoiceSample label="Escolha bloqueada" disabled />
        </div>
      </Panel>

      <Panel heading="Mensagens">
        <Message kind="info">Reconhecemos as colunas deste ficheiro. Confirme ou altere antes de importar.</Message>
        <Message kind="success" title="Regra criada." onClose={() => {}}>
          <p>12 movimentos foram alterados.</p>
        </Message>
        <Message kind="warning" title="3 linhas não foram importadas.">
          <p>Veja o motivo de cada uma na tabela.</p>
        </Message>
        <Message kind="danger">{messages.errors.unexpected}</Message>
      </Panel>

      <Panel heading="Montantes e categorias">
        <div className="gallery__row">
          <Amount text={NBSP('1 500,00 €')} direction="in" />
          <Amount text={NBSP('-45,10 €')} direction="out" />
        </div>
        <div className="gallery__row">
          <Category name="Supermercado" kind="spending" />
          <Category name="Salário" kind="income" />
          <Category name="Transferência entre contas próprias" kind="internal_transfer" />
          <Category name="Por categorizar" kind="uncategorized" />
        </div>
      </Panel>

      <Figures
        figures={[
          { label: 'Receitas menos despesas', value: NBSP('-1 234 567,89 €'), note: 'De 01/03/2026 a 31/03/2026', featured: true },
          { label: 'Receitas', value: NBSP('1 500,00 €'), direction: 'in' },
          { label: 'Despesas', value: NBSP('1 236 067,89 €'), direction: 'out' },
        ]}
      />

      <Panel>
        <CategoryTotals
          caption="Totais por categoria"
          headers={{ category: 'Categoria', total: 'Total' }}
          side="spending"
          empty="Sem totais"
          lines={[
            { id: '1', name: 'Habitação', kind: 'spending', total: NBSP('750,00 €'), share: '60%', size: 1 },
            { id: '2', name: 'Por categorizar', kind: 'uncategorized', total: NBSP('375,00 €'), share: '30%', size: 0.5 },
            { id: '3', name: 'Lazer e cultura', kind: 'spending', total: NBSP('125,00 €'), share: '10%', size: 0.17 },
          ]}
        />
      </Panel>

      <Panel>
        <TransactionsTable caption="Tabela de movimentos" />
        <PagesSample />
      </Panel>
      <Panel>
        <TransactionsTable caption="Tabela a carregar" loading />
      </Panel>
      <Panel>
        <Table
          caption="Linhas do ficheiro"
          narrow="scroll"
          rows={RAW_FILE}
          rowKey={(row) => row.join()}
          columns={['Data lançamento', 'Data valor', 'Descrição', 'Montante', 'Tipo', 'Saldo'].map(
            (header, index) => ({ key: header, header, cell: (row: string[]) => row[index] }),
          )}
        />
      </Panel>
      <Panel>
        <Table
          caption="Tabela sem linhas"
          rows={[]}
          rowKey={() => ''}
          columns={[
            { key: 'group', header: 'Grupo', cell: () => null },
            { key: 'total', header: 'Total', align: 'end', cell: () => null },
          ]}
        />
      </Panel>

      <Panel heading="Estado vazio">
        <EmptyState
          action={
            <ButtonLink to="/importar" icon="upload">
              Importar ficheiro
            </ButtonLink>
          }
        >
          Ainda não há movimentos. Importe um ficheiro de extrato.
        </EmptyState>
      </Panel>

      <Panel heading="Diálogos">
        <div className="gallery__row">
          <Button onClick={() => setDialog('confirm')}>Abrir confirmação</Button>
          <Button onClick={() => setDialog('busy')}>Abrir confirmação ocupada</Button>
          <Button onClick={() => setDialog('failed')}>Abrir confirmação com erro</Button>
          <Button onClick={() => setDialog('form')}>Abrir formulário</Button>
        </div>
      </Panel>

      {(dialog === 'confirm' || dialog === 'busy' || dialog === 'failed') && (
        <ConfirmDialog
          title="Eliminar esta importação?"
          confirmLabel="Eliminar importação"
          busyLabel="A eliminar…"
          busy={dialog === 'busy'}
          error={dialog === 'failed' ? messages.errors.unexpected : undefined}
          onConfirm={close}
          // The busy sample has nothing running that could end by itself.
          onCancel={close}
        >
          <p>
            Vão ser eliminados os 42 movimentos do ficheiro «março.csv» na conta «Conta à ordem CGD». Não é
            possível anular.
          </p>
        </ConfirmDialog>
      )}
      {dialog === 'form' && (
        <Dialog
          title="Criar uma regra?"
          onClose={close}
          actions={
            <>
              <Button onClick={close}>Não criar regra</Button>
              <Button variant="primary" onClick={close}>
                Criar regra
              </Button>
            </>
          }
        >
          <TextField label="Texto da regra" defaultValue="GINASIO INVENTADO" />
          <Message kind="info">Veja a proposta completa em «Regra: proposta».</Message>
        </Dialog>
      )}
    </main>
  );
}
