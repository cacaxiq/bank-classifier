import { useId, useState, type Ref } from 'react';
import { Link } from 'react-router';
import type { Category } from '../../api/client';
import { Button } from '../../components/Button';
import { CategoryMark } from '../../components/Category';
import { Panel } from '../../components/Panel';
import { Table, type Column } from '../../components/Table';
import { fillText, formatCount, formatCounted } from '../../format';
import { messages } from '../../messages';
import { movementsOf } from '../transactions/address';
import { RenameForm } from './RenameForm';

const copy = messages.categories;

/** What can be done to a category in its row. */
export type RowTask = 'rename' | 'kind' | 'delete';

/** The categories of one kind, each with what can be done to it. */
export function CategoriesPanel({
  kind,
  categories,
  headingRef,
  renaming,
  marking,
  onTask,
  onMark,
  onRenamed,
  onCancelRename,
  onGone,
}: {
  kind: Category['kind'];
  /** Undefined while they are on their way. */
  categories: readonly Category[] | undefined;
  headingRef: Ref<HTMLHeadingElement>;
  /** The one whose name is being written. */
  renaming: string | undefined;
  /** The marks on their way to be saved. */
  marking: Readonly<Record<string, boolean>>;
  onTask: (task: RowTask, category: Category) => void;
  onMark: (category: Category, fixed: boolean) => void;
  onRenamed: (category: Category) => void;
  onCancelRename: () => void;
  onGone: () => void;
}) {
  const form = useId();
  const [saving, setSaving] = useState(false);

  const taskButton = (task: RowTask, category: Category, label: string, named: string) => (
    <Button
      variant="quiet"
      data-category={category.id}
      data-task={task}
      aria-label={fillText(named, { name: category.name })}
      onClick={() => onTask(task, category)}
    >
      {label}
    </Button>
  );

  const fixed: Column<Category> = {
    key: 'fixed',
    header: copy.list.fixed,
    hint: copy.list.fixedHint,
    cell: (category) => {
      const busy = category.id in marking;
      return (
        <label className="fixed">
          <input
            type="checkbox"
            className="checkbox__box"
            checked={marking[category.id] ?? category.fixed_commitment}
            aria-busy={busy || undefined}
            onChange={({ target }) => !busy && onMark(category, target.checked)}
          />
          <span className="fixed__label">{copy.list.fixed}</span>{' '}
          <span className="visually-hidden">{fillText(copy.list.ofCategory, { name: category.name })}</span>
          {busy && <span className="spinner" aria-hidden="true" />}
        </label>
      );
    },
  };

  return (
    <Panel
      heading={copy.headings[kind]}
      headingRef={headingRef}
      // One category that is always there needs no number.
      actions={
        categories &&
        kind !== 'uncategorized' && <p className="note">{formatCounted(categories.length, copy.list.count)}</p>
      }
    >
      <div className={`categories categories--${kind}`}>
        <Table
          caption={copy.headings[kind]}
          captionHidden
          narrow="keep"
          loading={!categories}
          rows={categories ?? []}
          rowKey={({ id }) => id}
          empty={copy.list.none}
          columns={[
            {
              key: 'name',
              header: copy.list.name,
              rowHeader: true,
              cell: (category) =>
                category.id === renaming ? (
                  <RenameForm
                    id={form}
                    category={category}
                    busy={saving}
                    onBusy={setSaving}
                    onRenamed={onRenamed}
                    onCancel={onCancelRename}
                    onGone={onGone}
                  />
                ) : (
                  <span className={`category category--${category.kind}`}>
                    <CategoryMark kind={category.kind} />
                    <bdi>{category.name}</bdi>
                  </span>
                ),
            },
            {
              key: 'kind',
              header: copy.list.kind,
              align: 'label',
              cell: ({ is_system }) => (
                <>
                  {copy.kinds[kind]}
                  {is_system && <p className="note">{copy.list.protected}</p>}
                </>
              ),
            },
            ...(kind === 'spending' ? [fixed] : []),
            {
              key: 'transactions',
              header: copy.list.transactions,
              align: 'end',
              cell: ({ id, name, transaction_count: count }) => {
                const said = (
                  <>
                    {formatCount(count)}{' '}
                    <span className="unit">{formatCounted(count, copy.list.unit)}</span>
                  </>
                );
                return count === 0 ? (
                  said
                ) : (
                  <Link to={movementsOf({ categoryId: id })}>
                    {said}{' '}
                    <span className="visually-hidden">{fillText(copy.list.ofCategory, { name })}</span>
                  </Link>
                );
              },
            },
            {
              key: 'actions',
              header: copy.list.actions,
              headerHidden: true,
              align: 'actions',
              cell: (category) =>
                category.id === renaming ? (
                  <div className="row-actions row-actions--form">
                    <Button onClick={onCancelRename} disabled={saving}>
                      {messages.dialog.cancel}
                    </Button>
                    <Button type="submit" form={form} variant="primary" busy={saving} busyLabel={copy.rename.submitting}>
                      {copy.rename.submit}
                    </Button>
                  </div>
                ) : (
                  <div className={category.is_system ? 'row-actions row-actions--one' : 'row-actions'}>
                    {taskButton('rename', category, copy.list.rename, copy.list.renameOf)}
                    {!category.is_system && (
                      <>
                        {taskButton('kind', category, copy.list.changeKind, copy.list.changeKindOf)}
                        {taskButton('delete', category, copy.list.delete, copy.list.deleteOf)}
                      </>
                    )}
                  </div>
                ),
            },
          ]}
        />
      </div>
    </Panel>
  );
}
