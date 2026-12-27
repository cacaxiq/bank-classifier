import type { Account } from '../../api/client';
import { Button, ButtonLink } from '../../components/Button';
import { Icon } from '../../components/Icon';
import { EmptyState, Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { fillText, formatCount } from '../../format';
import { messages } from '../../messages';
import { importInto } from '../transactions/address';

const copy = messages.accounts;

/** Each account, with what the application knows of it. */
export function AccountsPanel({
  accounts,
  onDelete,
}: {
  accounts: readonly Account[] | undefined;
  onDelete: (account: Account) => void;
}) {
  return (
    <Panel>
      <div className="accounts">
        <Table
          caption={copy.title}
          captionHidden
          loading={!accounts}
          rows={accounts ?? []}
          rowKey={({ id }) => id}
          columns={[
            {
              key: 'name',
              header: copy.name,
              rowHeader: true,
              cell: ({ name, type }) => (
                <span className="account">
                  <span className={`account__mark account__mark--${type}`}>
                    <Icon name={type === 'credit_card' ? 'card' : 'wallet'} />
                  </span>
                  <bdi>{name}</bdi>
                </span>
              ),
            },
            { key: 'type', header: copy.type, cell: ({ type }) => copy.types[type] },
            {
              key: 'transactions',
              header: copy.transactions,
              align: 'end',
              cell: ({ transaction_count }) => formatCount(transaction_count),
            },
            {
              key: 'mapping',
              header: copy.mapping,
              hint: copy.mappingHint,
              align: 'label',
              cell: ({ has_mapping }) => (has_mapping ? copy.yes : copy.no),
            },
            {
              key: 'actions',
              header: copy.actions,
              headerHidden: true,
              align: 'actions',
              cell: (account) => (
                <div className="row-actions">
                  <Button
                    variant="quiet"
                    aria-label={fillText(copy.deleteOf, { name: account.name })}
                    onClick={() => onDelete(account)}
                  >
                    {copy.delete}
                  </Button>
                </div>
              ),
            },
          ]}
        />
      </div>
    </Panel>
  );
}

/** While no account has a movement: what to do next, with the account just created already chosen. */
export function NoTransactionsPanel({ accountId }: { accountId?: string }) {
  return (
    <Panel>
      <EmptyState
        title={copy.noTransactions.title}
        action={
          <ButtonLink to={importInto(accountId)} icon="upload">
            {copy.import}
          </ButtonLink>
        }
      >
        {copy.noTransactions.text}
      </EmptyState>
    </Panel>
  );
}
