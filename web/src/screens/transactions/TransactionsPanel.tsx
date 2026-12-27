import { useEffect, useImperativeHandle, useRef, type ReactNode, type Ref } from 'react';
import type { Account, Category as CategoryOfList, Transaction, TransactionOrder } from '../../api/client';
import { Amount } from '../../components/Amount';
import { ButtonLink } from '../../components/Button';
import { Category } from '../../components/Category';
import { Failure } from '../../components/Failure';
import { SelectField } from '../../components/Field';
import { focusInSight, focusIsLost, restOnHeading } from '../../components/focus';
import { Pages } from '../../components/Pages';
import { EmptyState, Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';
import { importInto, isBehindFigure, isSameButAccount, isSameList, movementsOf, reportOf, type Limits } from './address';
import { CategorySelect } from './CategorySelect';
import { LimitedTo } from './LimitedTo';
import type { ShownPage } from './walk';

const { list: copy, order: orders } = messages.transactions;

const ORDERS: readonly TransactionOrder[] = ['most_repeated', 'newest'];

/** For whoever shows the panel and something above it that goes away. */
export type PanelHandle = { focusHeading: () => void };

/** What is on the screen of a list. */
export type ListedPage = ShownPage & {
  /** The movement the list of a group began with: what the group is called here. */
  groupName?: string;
  /** The movements of the group were deleted. */
  groupGone?: boolean;
};

/** The movements, newest first, one page at a time: all, or those behind a figure. */
export function TransactionsPanel({
  page,
  limit,
  limits,
  visit,
  order,
  handle,
  accounts,
  categories,
  saving = {},
  asking,
  failed,
  covered = false,
  notice,
  onCorrect,
  onRetry,
  onTurn,
  onAskRule,
  onOrder,
}: {
  /** The last one read; undefined while the first is on its way. */
  page: ListedPage | undefined;
  limit: number;
  /** The ones the address asks for; the page shown can still be of others. */
  limits: Limits;
  /** Changes each time she follows a link, also to the category already shown. */
  visit?: string;
  /** The one chosen; the page shown can still be in the other. */
  order: TransactionOrder;
  handle?: Ref<PanelHandle>;
  /** Undefined while they are on their way. */
  accounts?: readonly Pick<Account, 'id' | 'name'>[];
  /** What each movement can change to; without them the names are only read. */
  categories: readonly CategoryOfList[] | undefined;
  /** By movement, the category on its way to be saved. */
  saving?: Readonly<Record<string, string>>;
  asking: boolean;
  /** Another page, or a newer reading, did not arrive: the rows stay. */
  failed: boolean;
  /** A dialog is open on top. */
  covered?: boolean;
  /** About what she has just done: stays in sight while she goes on. */
  notice?: ReactNode;
  onCorrect: (movement: Transaction, categoryId: string) => void;
  onRetry: () => void;
  onTurn: (where: 'next' | 'previous') => void;
  /** She wants to be offered a rule for a movement set by hand. */
  onAskRule: (movement: Transaction) => void;
  onOrder: (order: TransactionOrder) => void;
}) {
  const heading = useRef<HTMLHeadingElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const shown = useRef(page);
  const asked = useRef<{ limits: Limits; visit?: string }>({ limits: { accountId: limits.accountId }, visit });
  const arriving = useRef(false);
  const wasCovered = useRef(covered);
  /** The movement being corrected, then those after it, then those before. */
  const place = useRef<readonly string[]>([]);

  const startAtHeading = () => {
    heading.current?.focus({ preventScroll: true });
    heading.current?.closest('section')?.scrollIntoView?.({ block: 'start' });
  };
  // Another page is read from its beginning, once it is there. In another
  // order it is she who is still at the choice of the order.
  useEffect(() => {
    const before = shown.current;
    shown.current = page;
    if (!before || !page || before === page) {
      return;
    }
    if (page.order !== before.order || page.accountId !== before.accountId) {
      place.current = [];
    } else if (page.visit !== before.visit) {
      startAtHeading();
    }
  }, [page]);
  // Another set of movements too: at once, because what was pressed goes
  // away, and when it arrives, because the page is then of another height.
  useEffect(() => {
    const before = asked.current;
    asked.current = { limits, visit };
    if (!isSameButAccount(before.limits, limits)) {
      arriving.current = true;
      place.current = [];
      startAtHeading();
    } else if (before.limits.accountId !== limits.accountId) {
      // She is still at the choice of the account.
      place.current = [];
    } else if (before.visit !== visit) {
      startAtHeading();
    }
  }, [limits, visit]);
  const arrived = page !== undefined && isSameList(page, limits);
  useEffect(() => {
    if (arrived && arriving.current) {
      arriving.current = false;
      startAtHeading();
    }
  }, [arrived]);

  function selectOf(id: string) {
    return list.current?.querySelector<HTMLElement>(`[data-movement="${CSS.escape(id)}"]`);
  }
  const noticed = Boolean(notice);
  // After a correction the focus is on its row. When the row has left the
  // list it is on the heading, from where Tab goes on to the next movement.
  useEffect(() => {
    // The browser gives the focus back to where it was before the dialog,
    // which is not always the row: some do not focus a field that is clicked.
    const uncovered = wasCovered.current && !covered;
    wasCovered.current = covered;
    if (covered || place.current.length === 0 || !(uncovered || focusIsLost())) {
      return;
    }
    const [corrected, ...others] = place.current;
    const same = selectOf(corrected!);
    if (same) {
      same.focus({ preventScroll: true });
      return;
    }
    restOnHeading(heading.current, () => others.map(selectOf).find((select) => select));
  }, [page, covered, noticed]);
  useImperativeHandle(handle, () => ({
    focusHeading: () => restOnHeading(heading.current, () => place.current.map(selectOf).find((select) => select)),
  }));

  function workOn({ id }: Transaction) {
    const ids = page?.items.map((item) => item.id) ?? [];
    const index = ids.indexOf(id);
    place.current = [...ids.slice(index), ...ids.slice(0, index).reverse()];
  }

  const filter = page?.categoryId === undefined ? undefined : categories?.find(({ id }) => id === page.categoryId);
  const empty = page?.total_count === 0;
  const everything = movementsOf({ accountId: page?.accountId });
  return (
    <Panel
      heading={copy.heading}
      headingRef={heading}
      actions={page && <p className="note">{formatCounted(page.total_count, copy.count)}</p>}
    >
      {page && !page.groupGone && (isBehindFigure(page) || (page.categoryId !== undefined && !empty)) && (
        <LimitedTo
          page={page}
          category={filter}
          accountName={accounts?.find(({ id }) => id === page.accountId)?.name}
          everything={everything}
        />
      )}
      {page?.order !== undefined && !empty && (
        <div className="order">
          <SelectField
            label={orders.label}
            value={order}
            onChange={({ target }) => onOrder(target.value as TransactionOrder)}
          >
            {ORDERS.map((value) => (
              <option key={value} value={value}>
                {orders[value]}
              </option>
            ))}
          </SelectField>
        </div>
      )}
      {notice && <div className="notice">{notice}</div>}
      {empty ? (
        <NothingHere page={page} kind={filter?.kind} everything={everything} />
      ) : (
        <div ref={list} className="movements">
          <Table
            caption={copy.heading}
            captionHidden
            narrow="brief"
            rows={page?.items ?? []}
            loading={!page}
            refreshing={asking && page !== undefined}
            rowKey={({ id }) => id}
            columns={[
              {
                key: 'date',
                header: copy.date,
                align: 'fit',
                cell: ({ movement_date }) => formatDate(movement_date),
              },
              {
                key: 'description',
                header: copy.description,
                rowHeader: true,
                cell: ({ description }) => <bdi>{description}</bdi>,
              },
              {
                key: 'account',
                header: copy.account,
                align: 'label',
                cell: ({ account_name }) => <bdi className="movements__account">{account_name}</bdi>,
              },
              {
                key: 'amount',
                header: copy.amount,
                align: 'end',
                cell: ({ amount_cents, direction, category_kind }) => (
                  <>
                    <Amount text={formatMoney(amount_cents)} direction={direction} />
                    {category_kind === 'internal_transfer' && (
                      <>
                        {' '}
                        <span className="movements__apart">{copy.notCounted}</span>
                      </>
                    )}
                  </>
                ),
              },
              {
                key: 'category',
                header: copy.category,
                align: 'control',
                cell: (movement) =>
                  categories ? (
                    <CategorySelect
                      movement={movement}
                      categories={categories}
                      saving={saving[movement.id]}
                      onChoose={(chosen) => {
                        workOn(movement);
                        onCorrect(movement, chosen);
                      }}
                      onAskRule={() => {
                        workOn(movement);
                        onAskRule(movement);
                      }}
                    />
                  ) : (
                    <Category name={movement.category_name} kind={movement.category_kind} />
                  ),
              },
            ]}
          />
        </div>
      )}
      {page && failed && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusInSight(heading.current);
            onRetry();
          }}
        />
      )}
      {page && (
        <Pages
          offset={page.offset}
          limit={limit}
          total={page.total_count}
          more={page.more}
          onChange={(offset) => onTurn(offset > page.offset ? 'next' : 'previous')}
        />
      )}
    </Panel>
  );
}

/** Why the list is empty, and the way to one that is not. */
function NothingHere({
  page,
  kind,
  everything,
}: {
  page: ListedPage;
  kind: CategoryOfList['kind'] | undefined;
  everything: string;
}) {
  const showAll = (
    <ButtonLink to={everything} variant="secondary">
      {copy.showAll}
    </ButtonLink>
  );
  if (page.groupGone) {
    // She came from the report of that month, where the place was.
    const back = page.from !== undefined && page.from === page.to && (
      <ButtonLink to={reportOf({ month: page.from, accountId: page.accountId })}>{copy.toReport}</ButtonLink>
    );
    return (
      <EmptyState
        action={
          <>
            {back}
            {showAll}
          </>
        }
      >
        {copy.groupGone}
      </EmptyState>
    );
  }
  if (isBehindFigure(page)) {
    // The way out is above, with what the list is limited to.
    return <EmptyState title={kind === 'uncategorized' ? copy.allCategorizedWithin : copy.noneWithin} />;
  }
  const inAccount = page.accountId !== undefined;
  if (page.categoryId === undefined) {
    return (
      <EmptyState
        title={copy.noneInAccount}
        action={
          <ButtonLink to={importInto(page.accountId)} variant="secondary" icon="upload">
            {messages.transactions.import}
          </ButtonLink>
        }
      />
    );
  }
  const title =
    kind === 'uncategorized'
      ? inAccount
        ? copy.allCategorizedInAccount
        : copy.allCategorized
      : inAccount
        ? copy.noneInCategoryAndAccount
        : copy.noneInCategory;
  return <EmptyState title={title} action={showAll} />;
}
