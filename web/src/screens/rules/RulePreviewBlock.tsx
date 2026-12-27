import { useId } from 'react';
import type { HeldBack, RulePreview } from '../../api/client';
import { Button } from '../../components/Button';
import { FilledText } from '../../components/FilledText';
import { Icon } from '../../components/Icon';
import { formatCount, formatCounted } from '../../format';
import { messages } from '../../messages';

const copy = messages.rules.preview;

export const heldBackCount = (heldBack: readonly HeldBack[]) =>
  heldBack.reduce((sum, { transaction_count }) => sum + transaction_count, 0);

/** With the group a rule is for: how many movements it has, how many are
 * already in the category, and how many of other groups the rule would take too. */
type OfGroupNumbers = { count: number; already: number; others: number };
export type ShownPreview = RulePreview & { group?: OfGroupNumbers };

/** `offered`: from a movement just corrected; `new`: written from nothing; `changed`: one that exists. */
export type PreviewWording = 'offered' | 'new' | 'changed';

/**
 * What a rule would change, before it exists: how many movements match, how
 * many change and which, and which older rules keep the others. Announces its changes.
 */
export function RulePreviewBlock({
  preview,
  categoryName,
  state,
  wording = 'offered',
  onRetry,
}: {
  /** The last one read; undefined while the first is on its way. */
  preview: ShownPreview | undefined;
  /** The category the rule gives; undefined while none was chosen. */
  categoryName: string | undefined;
  /** `asking`: a newer one is on its way. */
  state: 'ready' | 'asking' | 'too-short' | 'no-letters' | 'failed';
  wording?: PreviewWording;
  onRetry: () => void;
}) {
  return (
    <div
      className="preview"
      role="status"
      aria-busy={state === 'asking' || undefined}
    >
      {state === 'asking' && <span className="spinner" aria-hidden="true" />}
      {state === 'too-short' && <p className="note">{copy.tooShort}</p>}
      {state === 'no-letters' && <p className="note">{copy.noLetters}</p>}
      {state === 'failed' && (
        <>
          <p>{copy.failed}</p>
          <div>
            <Button onClick={onRetry}>{messages.errors.retry}</Button>
          </div>
        </>
      )}
      {state === 'asking' && !preview && <p className="note">{messages.loading}</p>}
      {(state === 'ready' || state === 'asking') && preview && (
        <Numbers preview={preview} categoryName={categoryName} wording={wording} />
      )}
    </div>
  );
}

/** What a rule made for a group does not take of it, and what it takes besides. */
function OfGroup({ group: { count, already, others }, leftOut }: { group: OfGroupNumbers; leftOut: number }) {
  const ofGroup = messages.groups.rule;
  const left =
    leftOut === 0
      ? undefined
      : leftOut >= count
        ? ofGroup.leavesAll
        : formatCounted(leftOut, ofGroup.leaves, { total: formatCount(count) });
  return (
    <>
      {others > 0 && (
        <p className="preview__applies preview__group">
          <Icon name="warning" />
          <span>{formatCounted(others, ofGroup.others)}</span>
        </p>
      )}
      {left !== undefined && (
        <p className="preview__applies preview__group">
          <Icon name="warning" />
          <span>
            {left}
            {/* They stay where they should be: it is not something to correct. */}
            {already > 0 && ` ${formatCounted(already, ofGroup.already)}`}
          </span>
        </p>
      )}
    </>
  );
}

function Numbers({
  preview,
  categoryName,
  wording,
}: {
  preview: ShownPreview;
  categoryName: string | undefined;
  wording: PreviewWording;
}) {
  const examples = useId();
  /** Only of a rule that changes: what it decides now and would not any more. */
  const leaving = preview.released_count ?? 0;
  const heldBack = heldBackCount(preview.held_back);
  const more = preview.applies_count - preview.examples.reduce((sum, { count }) => sum + count, 0);
  const changed = wording === 'changed';
  // The movement corrected is not counted, so there the others are the "others".
  const matches = wording === 'offered' ? copy.matches : copy.matchesAll;
  const applies = categoryName === undefined ? copy.appliesToChosen : changed ? copy.stays : copy.applies;
  return (
    <>
      <p className="note">{formatCounted(preview.match_count, matches)}</p>
      <p className="preview__applies">
        <Icon name="success" />
        <span>
          <FilledText
            text={formatCounted(preview.applies_count, applies)}
            values={{ category: <bdi>{categoryName}</bdi> }}
          />
        </span>
      </p>
      {preview.group && <OfGroup group={preview.group} leftOut={preview.group_left_out_count ?? 0} />}
      {leaving > 0 && (
        <p className="preview__applies preview__leaves">
          <Icon name="out" />
          <span>{formatCounted(leaving, copy.leaves)}</span>
        </p>
      )}
      {preview.examples.length > 0 && (
        <div className="preview__examples">
          <p id={examples} className="visually-hidden">
            {changed ? copy.decidedExamples : copy.examples}
          </p>
          <ul aria-labelledby={examples}>
            {preview.examples.map(({ description, count }) => (
              <li key={description}>
                <bdi className="clamped" title={description}>
                  {description}
                </bdi>
                {count > 1 && <span className="note">{formatCounted(count, copy.times)}</span>}
              </li>
            ))}
          </ul>
          {more > 0 && <p className="note">{formatCounted(more, copy.more)}</p>}
        </div>
      )}
      {heldBack > 0 && (
        <div className="preview__held">
          <Icon name="warning" />
          <div>
            <p>{formatCounted(heldBack, copy.heldBack)}</p>
            <ul>
              {preview.held_back.map(({ rule_id, text, category_name, transaction_count }) => (
                <li key={rule_id}>
                  <FilledText
                    text={formatCounted(transaction_count, copy.olderRule)}
                    values={{ text: <bdi>{text}</bdi>, category: <bdi>{category_name}</bdi> }}
                  />
                </li>
              ))}
            </ul>
            <p className="note">{copy.priority}</p>
          </div>
        </div>
      )}
      {preview.match_count === 0 && <p className="note">{copy.later}</p>}
      {changed && <p className="note">{copy.released}</p>}
    </>
  );
}
