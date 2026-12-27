import { useState, type ReactNode } from 'react';
import { Link } from 'react-router';
import { ApiFailure, deleteRule, type RuleOutcome, type Transaction } from '../../api/client';
import { Button } from '../../components/Button';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { RULES_PATH } from './address';
import { HeldBackLines } from './HeldBackLines';
import { NamedRule } from './NamedRule';
import { heldBackCount } from './RulePreviewBlock';

const copy = messages.rules.created;

const isGone = (failure: unknown) => failure instanceof ApiFailure && failure.code === 'not_found';

type Task = 'undoing' | 'notUndone' | 'givingBack' | 'notGivenBack' | 'gone' | 'givenBack';

/**
 * What a rule did and, when older rules kept some movements, which ones and
 * what to do about it. The rule can be undone right here and, after it, the
 * correction it began with. Only the person closes it.
 */
export function RuleCreatedMessage({
  outcome: { rule, changed_count, held_back },
  earlier = false,
  corrected,
  uncategorizedName,
  onUndoing,
  onUndone,
  onGiveBack,
  onGone,
  onClose,
}: {
  outcome: RuleOutcome;
  /** She has done something else since: it only says which rule it is about. */
  earlier?: boolean;
  /** The movement the rule began with, as it is now. */
  corrected: Pick<Transaction, 'description' | 'category_name' | 'category_kind'>;
  /** Without it the movement cannot be given back. */
  uncategorizedName: string | undefined;
  /** The rule is about to go: from now on the movements can change. */
  onUndoing?: () => void;
  /** The rule is gone, by this button, and so many movements changed. Without it there is no button. */
  onUndone?: (changed: number) => void;
  /** Takes the category of the movement away. */
  onGiveBack: () => Promise<void>;
  /** The movement is no longer there. */
  onGone: () => void;
  onClose: () => void;
}) {
  const [task, setTask] = useState<Task>();
  /** How many movements changed when the rule was undone. */
  const [undone, setUndone] = useState<number>();

  async function undo(tell: (changed: number) => void) {
    setTask('undoing');
    onUndoing?.();
    let changed = 0;
    try {
      changed = (await deleteRule(rule.id)).changed_count;
    } catch (failure) {
      // Gone already: what she wanted is done.
      if (!isGone(failure)) {
        setTask('notUndone');
        return;
      }
    }
    setTask(undefined);
    setUndone(changed);
    tell(changed);
  }
  async function giveBack() {
    setTask('givingBack');
    try {
      await onGiveBack();
      setTask('givenBack');
    } catch (failure) {
      setTask(isGone(failure) ? 'gone' : 'notGivenBack');
      if (isGone(failure)) {
        onGone();
      }
    }
  }
  const failure = (text: string) => (
    <p className="message__failure" role="alert">
      {text}
    </p>
  );
  const aboutMovement = (text: string, category = corrected.category_name): ReactNode => (
    <FilledText
      text={text}
      values={{
        description: <bdi>{corrected.description}</bdi>,
        category: <bdi>{category}</bdi>,
        uncategorized: <bdi>{uncategorizedName}</bdi>,
      }}
    />
  );

  if (task === 'gone') {
    return <Message kind="info" title={messages.transactions.category.gone} onClose={onClose} />;
  }
  if (task === 'givenBack') {
    return <Message kind="success" title={aboutMovement(copy.givenBack, uncategorizedName)} onClose={onClose} />;
  }
  if (undone !== undefined) {
    const has = corrected.category_kind !== 'uncategorized' && uncategorizedName !== undefined;
    return (
      <Message
        kind={has ? 'warning' : 'success'}
        title={
          <NamedRule text={undone === 0 ? copy.undoneNothing : formatCounted(undone, copy.undone)} rule={rule} />
        }
        action={
          has && (
            <Button busy={task === 'givingBack'} busyLabel={copy.givingBack} onClick={() => void giveBack()}>
              {copy.giveBack}
            </Button>
          )
        }
        onClose={onClose}
      >
        <p>{aboutMovement(has ? copy.corrected : copy.withoutCategory)}</p>
        {task === 'notGivenBack' && failure(copy.notGivenBack)}
      </Message>
    );
  }
  const some = held_back.length > 0;
  // "0 movimentos" would sound like a failure, and the rule is there.
  const nothing = some ? copy.nothingChanged : copy.nothingYet;
  const said = changed_count === 0 ? nothing : formatCounted(changed_count, copy.changed);
  return (
    <Message
      kind={earlier ? 'info' : some ? 'warning' : 'success'}
      title={<NamedRule text={earlier ? copy.earlier : said} rule={rule} />}
      action={
        onUndone && (
          <Button busy={task === 'undoing'} busyLabel={copy.undoing} onClick={() => void undo(onUndone)}>
            {copy.undo}
          </Button>
        )
      }
      onClose={onClose}
    >
      {task === 'notUndone' && failure(copy.undoFailed)}
      {some && !earlier && (
        <>
          <HeldBackLines heldBack={held_back} />
          <p>
            {formatCounted(heldBackCount(held_back), copy.advice)}{' '}
            <FilledText text={copy.older} values={{ rules: <Link to={RULES_PATH}>{copy.olderLink}</Link> }} />
          </p>
        </>
      )}
    </Message>
  );
}
