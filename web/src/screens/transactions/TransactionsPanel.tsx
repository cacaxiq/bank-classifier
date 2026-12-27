import { useEffect, useImperativeHandle, useRef, type ReactNode, type Ref } from 'react';
import { Link } from 'react-router';
import type { Category as CategoryOfList, Transaction, TransactionOrder } from '../../api/client';
import { Amount } from '../../components/Amount';
import { ButtonLink } from '../../components/Button';
import { Category } from '../../components/Category';
import { Failure } from '../../components/Failure';
import { SelectField } from '../../components/Field';
import { FilledText } from '../../components/FilledText';
import { focusIsLost, restOnHeading } from '../../components/focus';
import { Pages } from '../../components/Pages';
import { EmptyState, Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';
import { MOVEMENTS_PATH } from './address';
import { CategorySelect } from './CategorySelect';
import type { ShownPage } from './walk';

const { list: copy, order: orders } = messages.transactions;

const ORDERS: readonly TransactionOrder[] = ['most_repeated', 'newest'];

/** For whoever shows the panel and something above it that goes away. */
export type PanelHandle = { focusHeading: () => void };

/** The movements, newest first, one page at a time: all, or of one category. */
export function TransactionsPanel({
  page,
  limit,
  categoryId,
  order,
  handle,
  categories,
  saving = {},
  asking,
  failed,
  covered = false,
  notice,
  onCorrect,
  onRetry,
  onOffset,
  onAskRule,
  onOrder,
}: {
  /** The last one read; undefined while the first is on its way. */
  page: ShownPage | undefined;
  limit: number;
  /** The one the address asks for; the page shown can still be of another. */
  categoryId?: string;
  /** The one chosen; the page shown can still be in the other. */
  order: TransactionOrder;
  handle?: Ref<PanelHandle>;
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
  onOffset: (offset: number) => void;
  /** She wants to be offered a rule for a movement set by hand. */
  onAskRule: (movement: Transaction) => void;
  onOrder: (order: TransactionOrder) => void;
}) {
  const heading = useRef<HTMLHeadingElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const shown = useRef(page);
  const shownFilter = useRef<string>(undefined);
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
    if (page.order !== before.order) {
      place.current = [];
    } else if (page.offset !== before.offset || (page.restarted && page.restarted !== before.restarted)) {
      startAtHeading();
    }
  }, [page]);
  // Another set of movements too: at once, because what was pressed goes
  // away, and when it arrives, because the page is then of another height.
  useEffect(() => {
    if (shownFilter.current !== categoryId) {
      shownFilter.current = categoryId;
      arriving.current = true;
      place.current = [];
      startAtHeading();
    }
  }, [categoryId]);
  const arrived = page !== undefined && page.categoryId === categoryId;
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
  const empty = page?.categoryId !== undefined && page.total_count === 0;
  return (
    <Panel
      heading={copy.heading}
      headingRef={heading}
      actions={page && <p className="note">{formatCounted(page.total_count, copy.count)}</p>}
    >
      {page?.categoryId !== undefined && !empty && (
        <div className="filter">
          {filter && (
            <p>
              <FilledText text={copy.only} values={{ category: <bdi>{filter.name}</bdi> }} />
            </p>
          )}
          <Link to={MOVEMENTS_PATH}>{copy.showAll}</Link>
        </div>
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
        <EmptyState
          title={filter?.kind === 'uncategorized' ? copy.allCategorized : copy.noneInCategory}
          action={
            <ButtonLink to={MOVEMENTS_PATH} variant="secondary">
              {copy.showAll}
            </ButtonLink>
          }
        />
      ) : (
        <div ref={list}>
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
                key: 'amount',
                header: copy.amount,
                align: 'end',
                cell: ({ amount_cents, direction }) => (
                  <Amount text={formatMoney(amount_cents)} direction={direction} />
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
            heading.current?.focus();
            onRetry();
          }}
        />
      )}
      {page && (
        <Pages
          offset={page.offset}
          limit={limit}
          total={page.total_count}
          more={page.restart !== undefined}
          onChange={onOffset}
        />
      )}
    </Panel>
  );
}
