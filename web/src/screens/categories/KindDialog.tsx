import { useRef, useState } from 'react';
import { changeCategory, type Category } from '../../api/client';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { ChoiceField } from '../../components/Field';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { isGone, KINDS, type Kind } from './name';
import { useCurrent, type CurrentTold } from './useCurrent';

const { kindChange: copy, kinds } = messages.categories;

const nothingMore = async () => undefined;

/**
 * One of the other two kinds is chosen, and then what it changes is said.
 * Nothing is sent before "Mudar tipo", which waits for both.
 */
export function KindDialog({
  category,
  onRead,
  onChanged,
  onCancel,
  onGone,
}: {
  category: Category;
  onChanged: (category: Category) => void;
  onCancel: () => void;
} & CurrentTold) {
  const { now, failed: notCounted, again } = useCurrent(category.id, nothingMore, { onRead, onGone });
  const first = useRef<HTMLInputElement>(null);
  const [chosen, setChosen] = useState<Kind>();
  const [failed, setFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const { name, kind: from } = now ?? category;
  // Another window can have given it the kind chosen here.
  const to = chosen === from ? undefined : chosen;

  async function change() {
    setFailed(false);
    setBusy(true);
    let changed: Category;
    try {
      changed = await changeCategory(category.id, { kind: to! });
    } catch (failure) {
      if (isGone(failure)) {
        onGone();
      } else {
        setBusy(false);
        setFailed(true);
      }
      return;
    }
    onChanged(changed);
  }
  const cancel = () => {
    if (!busy) {
      onCancel();
    }
  };

  return (
    <Dialog
      title={
        <FilledText
          text={to ? copy.question : copy.title}
          values={{ name: <bdi>{name}</bdi>, from: kinds[from], to: to && kinds[to] }}
        />
      }
      onClose={cancel}
      initialFocus={first}
      actions={
        <>
          <Button onClick={cancel} disabled={busy}>
            {messages.dialog.cancel}
          </Button>
          <Button
            variant="primary"
            waiting={!now || !to}
            busy={busy}
            busyLabel={copy.submitting}
            onClick={() => void change()}
          >
            {copy.submit}
          </Button>
        </>
      }
    >
      {/* Said, because Safari would leave a radio button out. */}
      <div
        ref={(choice) => {
          first.current = choice?.querySelector('input') ?? null;
        }}
      >
        <ChoiceField
          label={copy.choose}
          hint={messages.categories.form.kindHint}
          options={KINDS.filter((kind) => kind !== from).map((value) => ({ value, label: kinds[value] }))}
          value={to}
          disabled={busy}
          onChoose={setChosen}
        />
      </div>
      <div className="effect" role="status">
        {!to && <p className="note">{copy.notChosen}</p>}
        {to && (
          <>
            <p className="consequence">
              {now
                ? now.transaction_count === 0
                  ? copy.countsNone
                  : formatCounted(now.transaction_count, copy.counts)
                : notCounted
                  ? copy.notCounted
                  : copy.counting}
            </p>
            {now?.fixed_commitment && <p>{copy.markLost}</p>}
            <p>{copy.stays}</p>
          </>
        )}
      </div>
      {to && notCounted && (
        <div>
          <Button onClick={again}>{messages.errors.retry}</Button>
        </div>
      )}
      {failed && (
        <Message kind="danger">
          <p>{copy.failed}</p>
        </Message>
      )}
    </Dialog>
  );
}
