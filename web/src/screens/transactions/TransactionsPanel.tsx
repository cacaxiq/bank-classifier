import { useEffect, useRef, type ReactNode } from 'react';
import { Link } from 'react-router';
import type { Category as CategoryOfList, Transaction, TransactionPage } from '../../api/client';
import { Amount } from '../../components/Amount';
import { ButtonLink } from '../../components/Button';
import { Category } from '../../components/Category';
import { Failure } from '../../components/Failure';
import { FilledText } from '../../components/FilledText';
import { Pages } from '../../components/Pages';
import { EmptyState, Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { formatCounted, formatDate, formatMoney } from '../../format';
import { messages } from '../../messages';
import { MOVEMENTS_PATH } from './address';
import { CategorySelect } from './CategorySelect';

const copy = messages.transactions.list;

/** The movements, newest first, one page at a time: all, or of one category. */
export function TransactionsPanel({
  page,
  limit,
  categoryId,
  categories,
  saving = {},
  asking,
  failed,
  covered = false,
  notice,
  onCorrect,
  onRetry,
  onOffset,
}: {
  /** The last one read; undefined while the first is on its way. */
  page: (TransactionPage & { offset: number; categoryId?: string }) | undefined;
  limit: number;
  /** The one the address asks for; the page shown can still be of another. */
  categoryId?: string;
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
}) {
  const heading = useRef<HTMLHeadingElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const offset = page?.offset;
  const shownOffset = useRef(offset);
  const shownFilter = useRef<string>(undefined);
  const arriving = useRef(false);
  const wasCovered = useRef(covered);
  /** The movement being corrected, then those after it, then those before. */
  const place = useRef<readonly string[]>([]);

  const startAtHeading = () => {
    heading.current?.focus({ preventScroll: true });
    heading.current?.closest('section')?.scrollIntoView?.({ block: 'start' });
  };
  // Another page is read from its beginning, once it is there.
  useEffect(() => {
    const turned = shownOffset.current !== undefined && shownOffset.current !== offset;
    shownOffset.current = offset;
    if (turned) {
      startAtHeading();
    }
  }, [offset]);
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
    const selectOf = (id: string) => list.current?.querySelector<HTMLElement>(`[data-movement="${CSS.escape(id)}"]`);
    const [corrected, ...others] = place.current;
    const same = selectOf(corrected!);
    if (same) {
      same.focus({ preventScroll: true });
      return;
    }
    const title = heading.current;
    title?.focus({ preventScroll: true });
    function goOn(event: KeyboardEvent) {
      if (event.key === 'Tab' && !event.shiftKey) {
        const next = others.map(selectOf).find((select) => select);
        if (next) {
          event.preventDefault();
          next.focus();
        }
      }
    }
    title?.addEventListener('keydown', goOn);
    title?.addEventListener('blur', () => title.removeEventListener('keydown', goOn), { once: true });
  }, [page, covered, noticed]);

  function correct(movement: Transaction, chosen: string) {
    const ids = page?.items.map(({ id }) => id) ?? [];
    const index = ids.indexOf(movement.id);
    place.current = [...ids.slice(index), ...ids.slice(0, index).reverse()];
    onCorrect(movement, chosen);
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
                      onChoose={(chosen) => correct(movement, chosen)}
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
        <Pages offset={page.offset} limit={limit} total={page.total_count} onChange={onOffset} />
      )}
    </Panel>
  );
}

/** What had the focus is no longer there. */
const focusIsLost = () => document.activeElement === null || document.activeElement === document.body;
