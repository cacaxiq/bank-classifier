import { useEffect, useRef, useState } from 'react';
import { Link } from 'react-router';
import { changeCategory, listCategories, type Category } from '../api/client';
import { Button } from '../components/Button';
import { Failure } from '../components/Failure';
import { FilledText } from '../components/FilledText';
import { focusInSight, focusIsLost, restOnHeading } from '../components/focus';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { useFocusMain } from '../components/Shell';
import { fillText, formatCounted } from '../format';
import { messages } from '../messages';
import { useAnswer } from './answer';
import { CategoriesPanel, type RowTask } from './categories/CategoriesPanel';
import { CategoryDeletion, type Deleted } from './categories/CategoryDeletion';
import { CategoryDialog } from './categories/CategoryDialog';
import { KindDialog } from './categories/KindDialog';
import { byName, isGone, KINDS } from './categories/name';
import { RULES_PATH } from './rules/address';
import { MOVEMENTS_PATH, movementsOf } from './transactions/address';

const copy = messages.categories;
const KINDS_SHOWN = [...KINDS, 'uncategorized'] as const;

type Open = { task: 'create' } | { task: RowTask; category: Category };
type Done =
  | { what: 'created'; category: Category }
  | { what: 'renamed'; category: Category; before: string }
  | { what: 'moved'; category: Category }
  | { what: 'deleted'; deleted: Deleted }
  | { what: 'notMarked'; category: Category }
  | { what: 'gone' };

/** Where the focus goes on after something was done to a category. */
type Place =
  /** To a button of its row, wherever the row is now. */
  | { id: string; task: RowTask }
  /** The row has gone: to the heading of its table, and then to the row that took its place. */
  | { kind: Category['kind']; next: readonly string[] };

/** Every category, by its kind: seen, created, renamed, marked, changed and deleted. */
export function CategoriesScreen() {
  const focusMain = useFocusMain();
  const categories = useAnswer(listCategories);
  const [open, setOpen] = useState<Open>();
  const [done, setDone] = useState<{ about: Done; key: number }>();
  const [marking, setMarking] = useState<Readonly<Record<string, boolean>>>({});
  const [marked, setMarked] = useState<string>();
  const tables = useRef<HTMLDivElement>(null);
  const headings = useRef<Partial<Record<Category['kind'], HTMLHeadingElement | null>>>({});
  const place = useRef<Place>(undefined);
  /** Something was just done: the focus goes to `place` even when it is not lost. */
  const leaving = useRef(false);

  const buttonOf = (id: string, task: RowTask) =>
    tables.current?.querySelector<HTMLElement>(`[data-category="${CSS.escape(id)}"][data-task="${task}"]`);

  // The browser gives the focus back to what opened a dialog, when it is still
  // there. A row can have gone, or be in another table.
  useEffect(() => {
    const at = place.current;
    if (open || !at || !(leaving.current || focusIsLost())) {
      return;
    }
    leaving.current = false;
    if ('id' in at) {
      focusInSight(buttonOf(at.id, at.task));
    } else {
      restOnHeading(headings.current[at.kind] ?? null, () =>
        at.next.map((id) => buttonOf(id, 'rename')).find((button) => button),
      );
    }
  }, [open, done, categories.value]);

  function start(next: Open) {
    place.current = next.task === 'create' ? undefined : { id: next.category.id, task: next.task };
    setOpen(next);
  }
  function close() {
    setOpen(undefined);
  }
  function finish(about: Done, at?: Place) {
    if (at) {
      place.current = at;
      leaving.current = true;
    }
    setOpen(undefined);
    setDone((last) => ({ about, key: (last?.key ?? 0) + 1 }));
    categories.again();
  }
  /** The row that follows, then the others: those of the same table. */
  function afterRow({ id, kind }: Category): Place {
    const ids = (categories.value ?? []).filter((one) => one.kind === kind).map((one) => one.id);
    const index = ids.indexOf(id);
    return { kind, next: [...ids.slice(index + 1), ...ids.slice(0, Math.max(index, 0)).reverse()] };
  }
  const put = (category: Category) =>
    categories.update((all) => [...all.filter(({ id }) => id !== category.id), category].sort(byName));

  function gone(category: Category) {
    const at = afterRow(category);
    categories.update((all) => all.filter(({ id }) => id !== category.id));
    finish({ what: 'gone' }, at);
  }
  function renamed(category: Category, before: string) {
    put(category);
    finish({ what: 'renamed', category, before }, { id: category.id, task: 'rename' });
  }
  async function mark(category: Category, fixed: boolean) {
    setMarking((others) => ({ ...others, [category.id]: fixed }));
    setMarked(undefined);
    try {
      put(await changeCategory(category.id, { fixed_commitment: fixed }));
      setMarked(fillText(fixed ? copy.fixed.on : copy.fixed.off, { name: category.name }));
      setDone((last) => (last?.about.what === 'notMarked' ? undefined : last));
      categories.again();
    } catch (failure) {
      if (isGone(failure)) {
        gone(category);
      } else {
        setDone((last) => ({ about: { what: 'notMarked', category }, key: (last?.key ?? 0) + 1 }));
      }
    } finally {
      setMarking((all) => Object.fromEntries(Object.entries(all).filter(([id]) => id !== category.id)));
    }
  }

  return (
    <Page
      heading={copy.title}
      lede={copy.lede}
      actions={
        <Button variant="primary" icon="plus" onClick={() => start({ task: 'create' })}>
          {copy.create}
        </Button>
      }
    >
      {categories.failed && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            categories.again();
          }}
        />
      )}
      {done && (
        <div className="notice">
          <DoneMessage
            key={done.key}
            about={done.about}
            waiting={categories.value?.find(({ kind, transaction_count }) => kind === 'uncategorized' && transaction_count > 0)}
            onClose={() => setDone(undefined)} />
        </div>
      )}
      {/* The box itself shows it: this is for who does not see it. */}
      <p className="visually-hidden" role="status">
        {marked}
      </p>
      {(categories.value || categories.asking) && (
        <div className="kinds" ref={tables}>
          {KINDS_SHOWN.filter((kind) => categories.value || kind !== 'uncategorized').map((kind) => (
            <CategoriesPanel
              key={kind}
              kind={kind}
              categories={categories.value?.filter((category) => category.kind === kind)}
              headingRef={(heading) => {
                headings.current[kind] = heading;
              }}
              renaming={open?.task === 'rename' ? open.category.id : undefined}
              marking={marking}
              onTask={(task, category) => start({ task, category })}
              onMark={(category, fixed) => void mark(category, fixed)}
              onRenamed={(category) => open?.task === 'rename' && renamed(category, open.category.name)}
              onCancelRename={close}
              onGone={() => open?.task === 'rename' && gone(open.category)}
            />
          ))}
        </div>
      )}
      {open?.task === 'create' && (
        <CategoryDialog
          onCancel={close}
          onCreated={(category) => {
            put(category);
            finish({ what: 'created', category });
          }}
        />
      )}
      {open?.task === 'kind' && (
        <KindDialog
          category={open.category}
          onRead={(read) => categories.update(() => read)}
          onCancel={close}
          onGone={() => gone(open.category)}
          onChanged={(category) => {
            put(category);
            finish({ what: 'moved', category }, { id: category.id, task: 'kind' });
          }}
        />
      )}
      {open?.task === 'delete' && (
        <CategoryDeletion
          category={open.category}
          onRead={(read) => categories.update(() => read)}
          onCancel={close}
          onGone={() => gone(open.category)}
          onDeleted={(deleted) => {
            const at = afterRow(open.category);
            categories.update((all) =>
              all
                .filter(({ id }) => id !== deleted.category.id)
                .map((one) =>
                  one.id === deleted.receiver.id
                    ? { ...one, transaction_count: one.transaction_count + deleted.moved }
                    : one,
                ),
            );
            finish({ what: 'deleted', deleted }, at);
          }}
        />
      )}
    </Page>
  );
}

function DoneMessage({
  about,
  waiting,
  onClose,
}: {
  about: Done;
  /** The movements without a category, when there are any. */
  waiting: Category | undefined;
  onClose: () => void;
}) {
  switch (about.what) {
    case 'gone':
      return <Message kind="info" title={copy.gone} onClose={onClose} />;
    case 'notMarked':
      return (
        <Message
          kind="danger"
          title={<FilledText text={copy.fixed.failed} values={{ name: <bdi>{about.category.name}</bdi> }} />}
          onClose={onClose}
        />
      );
    case 'created':
      return (
        <Message
          kind="success"
          title={<FilledText text={copy.form.done} values={{ name: <bdi>{about.category.name}</bdi> }} />}
          onClose={onClose}
        >
          <p>
            <FilledText
              text={copy.form.next}
              values={{
                transactions: <Link to={MOVEMENTS_PATH}>{messages.transactions.title}</Link>,
                rules: <Link to={RULES_PATH}>{messages.rules.title}</Link>,
              }}
            />
            {/* She may have come from there, halfway through: what she has done is no longer in that list. */}
            {waiting && (
              <>
                {' '}
                <Link to={movementsOf({ categoryId: waiting.id })}>{copy.form.goOn}</Link>
              </>
            )}
          </p>
        </Message>
      );
    case 'renamed':
      return (
        <Message
          kind="success"
          title={
            <FilledText
              text={copy.rename.done}
              values={{ before: <bdi>{about.before}</bdi>, name: <bdi>{about.category.name}</bdi> }}
            />
          }
          onClose={onClose}
        />
      );
    case 'moved':
      return (
        <Message kind="success" title={copy.kindChange.done} onClose={onClose}>
          <p>
            <FilledText
              text={copy.kindChange.where}
              values={{ name: <bdi>{about.category.name}</bdi>, heading: copy.headings[about.category.kind] }}
            />
          </p>
        </Message>
      );
    case 'deleted':
      return <DeletedMessage deleted={about.deleted} onClose={onClose} />;
  }
}

function DeletedMessage({
  deleted: { category, receiver, moved, movedRules, removedRules },
  onClose,
}: {
  deleted: Deleted;
  onClose: () => void;
}) {
  const said = copy.deletion;
  const names = { name: <bdi>{category.name}</bdi>, receiver: <bdi>{receiver.name}</bdi> };
  return (
    <Message
      kind="success"
      title={
        moved === 0 && movedRules === 0 && removedRules === 0
          ? said.doneNothing
          : fillText(said.done, {
              moved: moved === 0 ? said.movedNone : formatCounted(moved, said.moved),
              removed:
                movedRules > 0
                  ? formatCounted(movedRules, said.movedRules)
                  : removedRules === 0
                    ? said.removedNone
                    : formatCounted(removedRules, said.removed),
            })
      }
      onClose={onClose}
    >
      {moved > 0 && (
        <p>
          <FilledText text={movedRules > 0 ? said.whereAll : said.where} values={names} />{' '}
          <Link to={movementsOf({ categoryId: receiver.id })}>
            <FilledText text={said.see} values={names} />
          </Link>
        </p>
      )}
      {moved === 0 && movedRules > 0 && (
        <p>
          <FilledText text={said.whereRules} values={names} />
        </p>
      )}
    </Message>
  );
}
