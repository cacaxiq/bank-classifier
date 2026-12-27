import type { ReactNode, Ref } from 'react';
import { Link } from 'react-router';
import type { Category as CategoryOfList, Group, GroupPage } from '../../api/client';
import { Category } from '../../components/Category';
import { CategoryPick } from '../../components/CategoryPick';
import { Pages } from '../../components/Pages';
import { EmptyState, Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { fillText, formatCount, formatCounted, formatMoney } from '../../format';
import { messages } from '../../messages';
import { groupAt, type GroupsPage } from './address';

const copy = messages.groups;

/** What a group can be given: having no category is not something to choose. */
export const categoriesToGive = (categories: readonly CategoryOfList[]) =>
  categories.filter(({ kind }) => kind !== 'uncategorized');

/** The choice of a category for the whole of a group, through a rule. */
export function GroupPick({
  group,
  categories,
  choosing,
  onChoose,
}: {
  group: Group;
  categories: readonly CategoryOfList[];
  /** The one chosen, while its rule is offered. */
  choosing: string | undefined;
  onChoose: (categoryId: string) => void;
}) {
  return (
    <CategoryPick
      data-choice={group.group_id}
      label={fillText(copy.chooseFor, { name: group.name })}
      none={copy.choose}
      value={choosing ?? ''}
      kind="uncategorized"
      categories={categoriesToGive(categories)}
      onChoose={onChoose}
    />
  );
}

/** The category of all its movements, "várias", or the choice of one while none of them has any. */
export function GroupCategory({
  group,
  categories,
  choosing,
  onChoose,
}: {
  group: Group;
  categories: readonly CategoryOfList[];
  /** The one chosen, while its rule is offered. */
  choosing: string | undefined;
  onChoose: (categoryId: string) => void;
}) {
  if (group.category_id === undefined) {
    return <span className="groups__mixed">{copy.list.mixed}</span>;
  }
  const known = categories.find(({ id }) => id === group.category_id);
  if (known?.kind !== 'uncategorized') {
    // Created meanwhile in another window: it is named all the same.
    return <Category name={group.category_name!} kind={known?.kind ?? 'spending'} />;
  }
  return <GroupPick group={group} categories={categories} choosing={choosing} onChoose={onChoose} />;
}

/** The groups, the largest total first, one page at a time. */
export function GroupsPanel({
  at,
  page,
  limit,
  categories,
  choosing,
  refreshing = false,
  headingRef,
  listRef,
  notice,
  emptyAccount,
  onChoose,
  onOffset,
}: {
  /** What the page shown is of. */
  at: GroupsPage;
  /** The last one read; undefined while the first is on its way. */
  page: (GroupPage & { offset: number }) | undefined;
  limit: number;
  categories: readonly CategoryOfList[];
  /** The group whose rule is being offered, and the category chosen for it. */
  choosing: { groupId: string; categoryId: string } | undefined;
  refreshing?: boolean;
  headingRef?: Ref<HTMLHeadingElement>;
  listRef?: Ref<HTMLDivElement>;
  /** About what she has just done: stays in sight while she goes on. */
  notice?: ReactNode;
  /** The account has no movement at all: the way to bring them. */
  emptyAccount?: ReactNode;
  onChoose: (group: Group, categoryId: string) => void;
  onOffset: (offset: number) => void;
}) {
  const heading = copy.list.heading[at.direction];
  return (
    <Panel
      heading={heading}
      headingRef={headingRef}
      actions={page && page.total_count > 0 && <p className="note">{formatCounted(page.total_count, copy.list.count)}</p>}
    >
      {notice && <div className="notice">{notice}</div>}
      {page?.total_count === 0 ? (
        <EmptyState action={emptyAccount}>
          {emptyAccount ? messages.transactions.list.noneInAccount : copy.list.empty}
        </EmptyState>
      ) : (
        <div className="groups" ref={listRef}>
          <Table
            caption={heading}
            captionHidden
            narrow="keep"
            rows={page?.items ?? []}
            loading={!page}
            refreshing={refreshing && page !== undefined}
            rowKey={({ group_id }) => group_id}
            columns={[
              {
                key: 'name',
                header: copy.list.name,
                rowHeader: true,
                cell: ({ group_id, name }) => (
                  <Link className="groups__name" to={groupAt(at, group_id)} data-group={group_id}>
                    <bdi className="clamped" title={name}>
                      {name}
                    </bdi>
                  </Link>
                ),
              },
              {
                key: 'count',
                header: copy.list.transactions,
                align: 'end',
                cell: ({ transaction_count: count }) => (
                  <>
                    {formatCount(count)}
                    <span className="groups__said"> {count === 1 ? copy.list.unit.one : copy.list.unit.other}</span>
                  </>
                ),
              },
              {
                key: 'total',
                header: copy.list.total,
                align: 'end',
                cell: ({ total_cents }) => <strong>{formatMoney(total_cents)}</strong>,
              },
              {
                key: 'average',
                header: copy.list.average,
                align: 'end',
                cell: ({ average_cents }) => (
                  <>
                    <span className="groups__said">{copy.list.averageShort} </span>
                    {formatMoney(average_cents)}
                  </>
                ),
              },
              {
                key: 'category',
                header: copy.list.category,
                align: 'control',
                cell: (group) => (
                  <GroupCategory
                    group={group}
                    categories={categories}
                    choosing={choosing?.groupId === group.group_id ? choosing.categoryId : undefined}
                    onChoose={(categoryId) => onChoose(group, categoryId)}
                  />
                ),
              },
            ]}
          />
        </div>
      )}
      {page && <Pages offset={page.offset} limit={limit} total={page.total_count} onChange={onOffset} />}
    </Panel>
  );
}
