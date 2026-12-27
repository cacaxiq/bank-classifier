import { useMemo, useRef, useState, type ReactNode, type Ref } from 'react';
import type { Category as CategoryOfList, Rule } from '../../api/client';
import { Button } from '../../components/Button';
import { Category } from '../../components/Category';
import { CategoryOptions } from '../../components/CategoryOptions';
import { CheckboxField, SelectField, TextField } from '../../components/Field';
import { Panel } from '../../components/Panel';
import { Table } from '../../components/Table';
import { fillText, formatCount, formatCounted } from '../../format';
import { messages } from '../../messages';
import { focusInSight } from '../../components/focus';

const copy = messages.rules.list;

/** For comparing: without case, accents or repeated spaces. */
const plain = (text: string) =>
  text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/\s+/g, ' ').trim();

/**
 * The rules from the oldest to the newest, and what limits the list. The
 * search is done here: its text goes nowhere.
 */
export function RulesPanel({
  rules,
  categories,
  refreshing = false,
  headingRef,
  listRef,
  notice,
  onChange,
  onDelete,
}: {
  /** All of them; undefined while they are on their way. */
  rules: readonly Rule[] | undefined;
  /** Those a rule can give; undefined while they are on their way, or were not read. */
  categories: readonly CategoryOfList[] | undefined;
  refreshing?: boolean;
  headingRef?: Ref<HTMLHeadingElement>;
  listRef?: Ref<HTMLDivElement>;
  /** About what she has just done: stays in sight while she goes on. */
  notice?: ReactNode;
  onChange: (rule: Rule) => void;
  onDelete: (rule: Rule) => void;
}) {
  const field = useRef<HTMLInputElement>(null);
  const [search, setSearch] = useState('');
  const [categoryId, setCategoryId] = useState('');
  const [onlyOwn, setOnlyOwn] = useState(false);

  const all = useMemo(() => (rules ?? []).map((rule, index) => ({ ...rule, position: index + 1 })), [rules]);
  const own = all.filter(({ origin }) => origin === 'own').length;
  const wanted = plain(search);
  const shown = all.filter(
    ({ text, category_name, category_id, origin }) =>
      (categoryId === '' || category_id === categoryId) &&
      (!onlyOwn || own === 0 || origin === 'own') &&
      (plain(text).includes(wanted) || plain(category_name).includes(wanted)),
  );
  const nothing = rules !== undefined && all.length === 0;
  const kinds = new Map(categories?.map(({ id, kind }) => [id, kind]));

  return (
    <Panel
      heading={copy.heading}
      headingRef={headingRef}
      actions={
        rules && (
          <p className="note" role="status">
            {shown.length === all.length
              ? formatCounted(all.length, copy.count)
              : fillText(copy.some, { shown: formatCount(shown.length), count: formatCount(all.length) })}
          </p>
        )
      }
    >
      {!nothing && (
        <div className="tools">
          <TextField
            ref={field}
            type="search"
            label={copy.search}
            value={search}
            onChange={({ target }) => setSearch(target.value)}
          />
          <SelectField
            label={copy.category}
            value={categoryId}
            disabled={!categories}
            onChange={({ target }) => setCategoryId(target.value)}
          >
            <option value="">{copy.everyCategory}</option>
            <CategoryOptions categories={categories ?? []} />
          </SelectField>
          {own > 0 && (
            <CheckboxField
              label={formatCounted(own, copy.onlyOwn)}
              checked={onlyOwn}
              onChange={({ target }) => setOnlyOwn(target.checked)}
            />
          )}
        </div>
      )}
      {rules && own === 0 && all.length > 0 && <p className="note">{copy.noneOwn}</p>}
      {notice && <div className="notice">{notice}</div>}
      {rules && all.length > 0 && shown.length === 0 ? (
        <div className="nothing">
          <p>{copy.nothingFound}</p>
          <Button
            onClick={() => {
              // This button is about to go away.
              focusInSight(field.current);
              setSearch('');
              setCategoryId('');
              setOnlyOwn(false);
            }}
          >
            {copy.showAll}
          </Button>
        </div>
      ) : (
        <div className="rules" ref={listRef}>
          <Table
            caption={copy.heading}
            captionHidden
            narrow="brief"
            rows={shown}
            loading={!rules}
            refreshing={refreshing && rules !== undefined}
            rowKey={({ id }) => id}
            empty={copy.none}
            columns={[
              { key: 'order', header: copy.order, align: 'fit', cell: ({ position }) => formatCount(position) },
              {
                key: 'text',
                header: copy.text,
                rowHeader: true,
                cell: ({ text, origin }) => (
                  <>
                    <bdi>{text}</bdi>
                    {origin === 'own' && (
                      <>
                        {' '}
                        <span className="badge">{copy.own}</span>
                      </>
                    )}
                  </>
                ),
              },
              {
                key: 'direction',
                header: copy.direction,
                align: 'direction',
                cell: ({ direction }) => messages.rules.direction[direction],
              },
              {
                key: 'category',
                header: copy.category,
                align: 'label',
                cell: ({ category_id, category_name }) => {
                  const kind = kinds.get(category_id);
                  return kind ? <Category name={category_name} kind={kind} /> : category_name;
                },
              },
              {
                key: 'decided',
                header: copy.decided,
                hint: copy.decidedHint,
                align: 'end',
                cell: ({ decided_count }) => (
                  <>
                    {formatCount(decided_count)}
                    <span className="table__unit"> {formatCounted(decided_count, copy.decidedUnit)}</span>
                  </>
                ),
              },
              {
                key: 'actions',
                header: copy.actions,
                headerHidden: true,
                align: 'actions',
                cell: (rule) => (
                  <div className="row-actions">
                    <Button
                      variant="quiet"
                      data-rule={rule.id}
                      disabled={!categories}
                      aria-label={fillText(copy.changeOf, { text: rule.text })}
                      onClick={() => onChange(rule)}
                    >
                      {copy.change}
                    </Button>
                    <Button
                      variant="quiet"
                      aria-label={fillText(copy.deleteOf, { text: rule.text })}
                      onClick={() => onDelete(rule)}
                    >
                      {copy.delete}
                    </Button>
                  </div>
                ),
              },
            ]}
          />
        </div>
      )}
    </Panel>
  );
}
