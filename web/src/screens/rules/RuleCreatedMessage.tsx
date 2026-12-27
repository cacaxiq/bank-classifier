import { useState, type ReactNode } from 'react';
import { Link } from 'react-router';
import { ApiFailure, deleteRule, type LeftByHand as Left, type Rule, type RuleOutcome, type Transaction } from '../../api/client';
import { Button } from '../../components/Button';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { RULES_PATH } from './address';
import { HeldBackLines } from './HeldBackLines';
import { LeftByHand } from './LeftByHand';
import { NamedRule } from './NamedRule';
import { heldBackCount } from './RulePreviewBlock';

const copy = messages.rules.created;

/** For comparing as the application does: without case, accents, repeated spaces or invisible characters. */
const plainText = (text: string) =>
  text.normalize('NFD').replace(/[\p{M}\p{Cf}]/gu, '').toUpperCase().replace(/\s+/g, ' ').trim();

const isGone = (failure: unknown) => failure instanceof ApiFailure && failure.code === 'not_found';

type Corrected = Pick<Transaction, 'description' | 'category_name' | 'category_kind'>;

/**
 * What stays set by hand, without the movement corrected, which is spoken of
 * apart. Undefined when there is nothing else.
 */
function othersThan(
  { description, category_name }: Corrected,
  rule: Rule,
  left: Left | undefined,
): Left | undefined {
  if (!left || category_name !== rule.category_name) {
    // It has gone to another category: it is not one of them.
    return left;
  }
  const named = left.examples.some((example) => example.description === description);
  const hidden = left.transaction_count > left.examples.reduce((sum, { count }) => sum + count, 0);
  // Not among the examples, it can be one of those that are not named: when the rule took it.
  if (!named && !(hidden && plainText(description).includes(plainText(rule.text)))) {
    return left;
  }
  const examples = left.examples
    .map((example) => (example.description === description ? { ...example, count: example.count - 1 } : example))
    .filter(({ count }) => count > 0);
  return left.transaction_count === 1 ? undefined : { transaction_count: left.transaction_count - 1, examples };
}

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
  corrected: Corrected;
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
  /** What undoing the rule did: how many movements changed, and what stays set by hand. */
  const [undone, setUndone] = useState<{ changed: number; left?: Left }>();

  async function undo(tell: (changed: number) => void) {
    setTask('undoing');
    onUndoing?.();
    let done: { changed: number; left?: Left } = { changed: 0 };
    try {
      const { changed_count, left_by_hand } = await deleteRule(rule.id);
      // The movement corrected has a sentence of its own.
      done = { changed: changed_count, left: othersThan(corrected, rule, left_by_hand) };
    } catch (failure) {
      // Gone already: what she wanted is done.
      if (!isGone(failure)) {
        setTask('notUndone');
        return;
      }
    }
    setTask(undefined);
    setUndone(done);
    tell(done.changed);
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

  const others = undone?.left && <LeftByHand left={undone.left} of={rule} others />;

  if (task === 'gone') {
    return <Message kind="info" title={messages.transactions.category.gone} onClose={onClose} />;
  }
  if (task === 'givenBack') {
    return (
      <Message
        kind={others ? 'warning' : 'success'}
        title={aboutMovement(copy.givenBack, uncategorizedName)}
        onClose={onClose}
      >
        {others}
      </Message>
    );
  }
  if (undone !== undefined) {
    const has = corrected.category_kind !== 'uncategorized' && uncategorizedName !== undefined;
    return (
      <Message
        kind={has || others ? 'warning' : 'success'}
        title={
          <NamedRule text={undone.changed === 0 ? copy.undoneNothing : formatCounted(undone.changed, copy.undone)} rule={rule} />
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
        {others}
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
