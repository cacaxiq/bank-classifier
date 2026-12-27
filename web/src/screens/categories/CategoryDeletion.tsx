import { useId, useState } from 'react';
import { Link } from 'react-router';
import { ApiFailure, deleteCategory, listRules, type Category, type Rule, type RulesOfDeleted } from '../../api/client';
import { Button } from '../../components/Button';
import { CategoryOptions } from '../../components/CategoryOptions';
import { ConfirmDialog } from '../../components/Dialog';
import { ChoiceField, SelectField } from '../../components/Field';
import { FilledText } from '../../components/FilledText';
import { Message } from '../../components/Message';
import { fillText, formatCounted } from '../../format';
import { messages } from '../../messages';
import { RULES_PATH } from '../rules/address';
import { NamedRule } from '../rules/NamedRule';
import { isGone } from './name';
import { useCurrent, type CurrentTold } from './useCurrent';

const copy = messages.categories.deletion;

/** More rules than these are read in a frame of their own. */
const RULES_IN_SIGHT = 5;

/** What went with the category, as the application says, and where. */
export type Deleted = {
  category: Category;
  receiver: Category;
  moved: number;
  movedRules: number;
  removedRules: number;
};

/** How many movements move and what becomes of how many rules: the text of the catalogue, with the place of the name. */
function consequenceOf(moving: number, going: number, rules: RulesOfDeleted) {
  if (moving === 0) {
    return going === 0 ? copy.nothing : formatCounted(going, rules === 'move' ? copy.onlyRulesMove : copy.onlyRemoves);
  }
  if (going > 0 && rules === 'move') {
    return fillText(copy.together, {
      movements: formatCounted(moving, copy.movements),
      rules: formatCounted(going, copy.ofRules),
    });
  }
  const moves = formatCounted(moving, copy.moves);
  return going === 0
    ? fillText(copy.onlyMoves, { moves })
    : fillText(copy.both, { moves, removes: formatCounted(going, copy.removes) });
}

/**
 * Asks before a category goes: how many movements move and where, and what
 * becomes of its rules. They follow the movements unless she says otherwise;
 * no rule gives «Por categorizar», so there they are deleted. The numbers are read when the question opens; until they
 * are known, only "Cancelar" can be pressed.
 */
export function CategoryDeletion({
  category,
  onRead,
  onDeleted,
  onCancel,
  onGone,
}: {
  category: Category;
  onDeleted: (deleted: Deleted) => void;
  onCancel: () => void;
} & CurrentTold) {
  const rulesHeading = useId();
  const { now, categories, more: rules, failed: notCounted, again } = useCurrent(category.id, listRules, { onRead, onGone });
  const [receiverId, setReceiverId] = useState<string>();
  const [rulesChosen, setRulesChosen] = useState<RulesOfDeleted>('move');
  const [receiverError, setReceiverError] = useState<string>();
  const [state, setState] = useState<'busy' | 'failed'>();

  const receivers = categories?.filter(({ id }) => id !== category.id) ?? [];
  const uncategorized = receivers.find(({ kind }) => kind === 'uncategorized');
  const receiver = receivers.find(({ id }) => id === receiverId) ?? uncategorized;
  const moving = now?.transaction_count ?? 0;
  const going = rules?.length ?? 0;
  const rulesCanMove = going > 0 && receiver !== undefined && receiver.kind !== 'uncategorized';
  const becomes = rulesCanMove ? rulesChosen : 'delete';
  const ofRules = (forms: { readonly one: string; readonly other: string }, name = receiver?.name ?? '') =>
    fillText(going === 1 ? forms.one : forms.other, { receiver: name });
  /** The bill stops being apart when it goes to where things count. */
  const cardPayments = now !== undefined && rules !== undefined && canHaveCardPayments(now, rules);
  const countsNow = receiver !== undefined && receiver.kind !== 'internal_transfer';

  async function remove(from: Category, to: Category) {
    setReceiverError(undefined);
    setState('busy');
    try {
      const { moved_transactions, moved_rules, deleted_rules } = await deleteCategory(from.id, to.id, becomes);
      onDeleted({
        category: from,
        receiver: to,
        moved: moved_transactions,
        movedRules: moved_rules,
        removedRules: deleted_rules.length,
      });
    } catch (failure) {
      if (isGone(failure)) {
        onGone();
      } else if (failure instanceof ApiFailure && failure.code === 'validation_failed') {
        // The one that receives was deleted in another window.
        setState(undefined);
        setReceiverId(undefined);
        setReceiverError(copy.receiverGone);
        again();
      } else {
        setState('failed');
      }
    }
  }

  return (
    <ConfirmDialog
      title={<FilledText text={copy.title} values={{ name: <bdi>{(now ?? category).name}</bdi> }} />}
      confirmLabel={copy.submit}
      busyLabel={copy.submitting}
      busy={state === 'busy'}
      waiting={!now || !receiver}
      error={state === 'failed' ? copy.failed : undefined}
      onConfirm={() => void remove(now!, receiver!)}
      onCancel={onCancel}
    >
      <p className="consequence" role="status">
        {now && rules ? (
          <FilledText text={consequenceOf(moving, going, becomes)} values={{ name: <bdi>{now.name}</bdi> }} />
        ) : notCounted ? (
          copy.notCounted
        ) : (
          copy.counting
        )}
      </p>
      <p>{copy.final}</p>
      {notCounted && (
        <div>
          <Button onClick={again}>{messages.errors.retry}</Button>
        </div>
      )}
      {now && receiver && (moving > 0 || going > 0) && (
        <div className="receiver">
          <SelectField
            label={moving > 0 ? copy.receiver : copy.receiverOfRules}
            error={receiverError}
            value={receiver.id}
            disabled={state === 'busy'}
            onChange={({ target }) => {
              setReceiverId(target.value);
              setReceiverError(undefined);
            }}
          >
            <CategoryOptions categories={receivers} />
          </SelectField>
          <div role="status">
            {moving > 0 && countsInAnotherWay(now, receiver) && <p>{copy.countsAs[receiver.kind]}</p>}
            {moving > 0 && receiver.kind === 'uncategorized' && <p>{copy.uncategorized}</p>}
          </div>
          {cardPayments && countsNow && moving > 0 && (
            <Message kind="warning">
              <p>{copy.cardCountsTwice[receiver.kind === 'income' ? 'income' : 'spending']}</p>
            </Message>
          )}
          {rulesCanMove && (
            <ChoiceField
              label={copy.whichRules}
              options={[
                { value: 'move', label: ofRules(copy.rulesMove) },
                { value: 'delete', label: ofRules(copy.rulesGo) },
              ]}
              value={rulesChosen}
              disabled={state === 'busy'}
              onChoose={setRulesChosen}
            />
          )}
        </div>
      )}
      {rules && rules.length > 0 && (
        <div className="going">
          <p id={rulesHeading} className="going__heading">
            {ofRules(becomes === 'move' ? copy.rulesMoving : copy.rules)}
          </p>
          <div
            className="going__rules"
            // Read with the arrows when it has more than fits.
            {...(rules.length > RULES_IN_SIGHT
              ? { role: 'region', 'aria-labelledby': rulesHeading, tabIndex: 0 }
              : {})}
          >
            <ul aria-labelledby={rulesHeading}>
              {rules.map((rule) => (
                <li key={rule.id}>
                  <NamedRule
                    text="{rule}"
                    rule={becomes === 'move' ? { ...rule, category_name: receiver!.name } : rule}
                  />
                </li>
              ))}
            </ul>
          </div>
          <p className="note">
            {becomes === 'move' ? (
              ofRules(copy.rulesGoOn)
            ) : (
              <FilledText
                text={ofRules(copy.keepRules)}
                values={{ rules: <Link to={RULES_PATH}>{messages.rules.title}</Link> }}
              />
            )}
          </p>
        </div>
      )}
      {cardPayments && (countsNow || becomes === 'delete') && <p>{copy.cardPayments}</p>}
    </ConfirmDialog>
  );
}

/**
 * The application finds the payments of a card by the starting rules that
 * point at an internal transfer, and no other starting rule does. She can have
 * pointed one there herself, so what is said begins with "Se".
 */
const canHaveCardPayments = ({ kind }: Category, rules: readonly Rule[]) =>
  kind === 'internal_transfer' && rules.some(({ origin }) => origin === 'starting');

/** Without a category the sign tells, as it does for almost all that is spending or income. */
const countsInAnotherWay = (from: Category, to: Category) =>
  from.kind !== to.kind && (to.kind !== 'uncategorized' || from.kind === 'internal_transfer');
