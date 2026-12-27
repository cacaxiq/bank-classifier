import { useId } from 'react';
import type { HeldBack, RulePreview } from '../../api/client';
import { Button } from '../../components/Button';
import { FilledText } from '../../components/FilledText';
import { Icon } from '../../components/Icon';
import { formatCounted } from '../../format';
import { messages } from '../../messages';

const copy = messages.rules.preview;

export const heldBackCount = (heldBack: readonly HeldBack[]) =>
  heldBack.reduce((sum, { transaction_count }) => sum + transaction_count, 0);

/**
 * What a rule would change, before it exists: how many movements match, how
 * many change and which, and which older rules keep the others. Announces its changes.
 */
export function RulePreviewBlock({
  preview,
  categoryName,
  state,
  onRetry,
}: {
  /** The last one read; undefined while the first is on its way. */
  preview: RulePreview | undefined;
  /** The category the rule gives. */
  categoryName: string;
  /** `asking`: a newer one is on its way. */
  state: 'ready' | 'asking' | 'too-short' | 'no-letters' | 'failed';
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
      {(state === 'ready' || state === 'asking') && preview && <Numbers preview={preview} categoryName={categoryName} />}
    </div>
  );
}

function Numbers({ preview, categoryName }: { preview: RulePreview; categoryName: string }) {
  const examples = useId();
  const heldBack = heldBackCount(preview.held_back);
  const more = preview.applies_count - preview.examples.reduce((sum, { count }) => sum + count, 0);
  return (
    <>
          <p className="note">{formatCounted(preview.match_count, copy.matches)}</p>
          <p className="preview__applies">
            <Icon name="success" />
            <span>
              <FilledText
                text={formatCounted(preview.applies_count, copy.applies)}
                values={{ category: <bdi>{categoryName}</bdi> }}
              />
            </span>
          </p>
          {preview.examples.length > 0 && (
            <div className="preview__examples">
              <p id={examples} className="visually-hidden">
                {copy.examples}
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
    </>
  );
}
