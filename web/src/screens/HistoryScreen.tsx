import { useCallback, useEffect, useRef, useState } from 'react';
import { ApiFailure, deleteImport, listImports, type Import } from '../api/client';
import { ConfirmDialog } from '../components/Dialog';
import { Failure } from '../components/Failure';
import { FilledText } from '../components/FilledText';
import { focusIsLost, restOnHeading } from '../components/focus';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { useFocusMain } from '../components/Shell';
import { formatCounted } from '../format';
import { messages } from '../messages';
import { useAnswer } from './answer';
import { ImportsPanel } from './history/ImportsPanel';
import { readPage } from './pages';

const copy = messages.history;

const PAGE_SIZE = 50;

/** How many movements went, or that the import was not there any more. */
type Done = { removed: number } | 'gone';

/** Every file imported, and the way back from one that should not be here. */
export function HistoryScreen() {
  const focusMain = useFocusMain();
  const wanted = useRef(0);
  const page = useAnswer(
    useCallback(async () => {
      const asked = wanted.current;
      const answer = await readPage((offset) => listImports({ limit: PAGE_SIZE, offset }), asked, PAGE_SIZE);
      if (asked === wanted.current) {
        wanted.current = answer.offset;
      }
      return answer;
    }, []),
  );
  const [asking, setAsking] = useState<Import>();
  const [deleting, setDeleting] = useState<'busy' | 'failed'>();
  const [done, setDone] = useState<{ what: Done; key: number }>();
  const heading = useRef<HTMLHeadingElement>(null);
  const list = useRef<HTMLDivElement>(null);
  /** The import after the one deleted, then the others after it, then those before. */
  const place = useRef<readonly string[]>([]);
  /** She deleted something here: until then the focus is not ours to move. */
  const acted = useRef(false);
  const leaving = useRef(false);

  const offset = page.value?.offset;
  const shownOffset = useRef(offset);
  // Another page is read from its beginning, once it is there.
  useEffect(() => {
    const turned = shownOffset.current !== undefined && shownOffset.current !== offset;
    shownOffset.current = offset;
    if (turned) {
      heading.current?.focus({ preventScroll: true });
      heading.current?.closest('section')?.scrollIntoView?.({ block: 'start' });
    }
  }, [offset]);
  // The row went away with its button, or the message with its own.
  useEffect(() => {
    if (asking || !acted.current || !(leaving.current || focusIsLost())) {
      return;
    }
    leaving.current = false;
    restOnHeading(heading.current, () =>
      place.current
        .map((id) => list.current?.querySelector<HTMLElement>(`[data-import="${CSS.escape(id)}"]`))
        .find((button) => button),
    );
  }, [asking, done, page.value]);

  function finish(what: Done) {
    const ids = page.value?.items.map(({ id }) => id) ?? [];
    const index = ids.indexOf(asking!.id);
    place.current = [...ids.slice(index + 1), ...ids.slice(0, index).reverse()];
    acted.current = true;
    leaving.current = true;
    setAsking(undefined);
    setDone((last) => ({ what, key: (last?.key ?? 0) + 1 }));
    page.again();
  }
  async function remove({ id }: Import) {
    setDeleting('busy');
    try {
      const { removed_transactions: removed } = await deleteImport(id);
      // The row goes at once, and stays away if the new reading fails.
      page.update((last) => ({
        ...last,
        items: last.items.filter((item) => item.id !== id),
        total_count: last.total_count - 1,
      }));
      finish({ removed });
    } catch (failure) {
      if (failure instanceof ApiFailure && failure.code === 'not_found') {
        finish('gone');
      } else {
        setDeleting('failed');
      }
    }
  }

  return (
    <Page heading={copy.title} lede={copy.lede}>
      {page.failed && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            page.again();
          }}
        />
      )}
      {(page.value || page.asking) && (
        <ImportsPanel
          page={page.value}
          limit={PAGE_SIZE}
          refreshing={page.asking}
          headingRef={heading}
          listRef={list}
          notice={done && <DoneMessage key={done.key} done={done.what} onClose={() => setDone(undefined)} />}
          onDelete={(row) => {
            setDeleting(undefined);
            setAsking(row);
          }}
          onOffset={(next) => {
            wanted.current = next;
            page.again();
          }}
        />
      )}
      {asking && (
        <ConfirmDialog
          title={
            <FilledText
              text={copy.deletion.title}
              values={{ file: <bdi>{asking.file_name}</bdi>, account: <bdi>{asking.account_name}</bdi> }}
            />
          }
          confirmLabel={copy.deletion.submit}
          busyLabel={copy.deletion.submitting}
          busy={deleting === 'busy'}
          error={deleting === 'failed' ? copy.deletion.failed : undefined}
          onConfirm={() => void remove(asking)}
          onCancel={() => setAsking(undefined)}
        >
          <p className="consequence">
            {asking.transaction_count === 0
              ? copy.deletion.removesNone
              : formatCounted(asking.transaction_count, copy.deletion.removes)}
          </p>
          {asking.transaction_count > 0 && (
            <>
              <p>{copy.deletion.keeps}</p>
              <p>{copy.deletion.again}</p>
            </>
          )}
        </ConfirmDialog>
      )}
    </Page>
  );
}

function DoneMessage({ done, onClose }: { done: Done; onClose: () => void }) {
  if (done === 'gone') {
    return <Message kind="info" title={copy.gone} onClose={onClose} />;
  }
  return (
    <Message
      kind="success"
      title={done.removed === 0 ? copy.deletion.doneNothing : formatCounted(done.removed, copy.deletion.done)}
      onClose={onClose}
    />
  );
}
