import { useCallback, useEffect, useRef } from 'react';
import { listRules, type Rule } from '../../api/client';
import { Button } from '../../components/Button';
import { ConfirmDialog } from '../../components/Dialog';
import { FilledText } from '../../components/FilledText';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { useAnswer } from '../answer';

const copy = messages.rules.deletion;

/**
 * Asks before a rule goes. How many movements it decides is read when the
 * question opens: an import or another window can have changed it since the
 * list was read. Until it is known, only "Cancelar" can be pressed.
 */
export function RuleDeletion({
  rule,
  state,
  onRead,
  onConfirm,
  onCancel,
  onGone,
}: {
  rule: Rule;
  state: 'busy' | 'failed' | undefined;
  /** Hands over the rules as they are now. */
  onRead: (change: () => Rule[]) => void;
  onConfirm: () => void;
  onCancel: () => void;
  onGone: () => void;
}) {
  const rules = useAnswer(useCallback(() => listRules(), []));
  const now = rules.value?.find(({ id }) => id === rule.id);
  const tell = useRef({ onRead, onGone });
  useEffect(() => {
    tell.current = { onRead, onGone };
  });
  useEffect(() => {
    if (rules.value) {
      const read = rules.value;
      tell.current.onRead(() => read);
      if (!read.some(({ id }) => id === rule.id)) {
        tell.current.onGone();
      }
    }
  }, [rules.value, rule.id]);

  return (
    <ConfirmDialog
      title={<FilledText text={copy.title} values={{ text: <bdi>{rule.text}</bdi> }} />}
      confirmLabel={copy.submit}
      busyLabel={copy.submitting}
      busy={state === 'busy'}
      waiting={!now}
      error={state === 'failed' ? copy.failed : undefined}
      onConfirm={onConfirm}
      onCancel={onCancel}
    >
      <p className="consequence" role="status">
        {now
          ? now.decided_count === 0
            ? copy.decidesNone
            : formatCounted(now.decided_count, copy.decides)
          : rules.failed
            ? copy.notCounted
            : copy.counting}
      </p>
      {rules.failed && !now && (
        <div>
          <Button onClick={rules.again}>{messages.errors.retry}</Button>
        </div>
      )}
      <p>{copy.effect}</p>
      <p>
        {copy.rest} {copy.byHand}
      </p>
      <p>{rule.origin === 'starting' ? copy.starting : copy.final}</p>
    </ConfirmDialog>
  );
}
