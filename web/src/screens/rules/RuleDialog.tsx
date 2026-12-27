import { createRule, type RuleOutcome } from '../../api/client';
import { messages } from '../../messages';
import { RuleFormDialog, type RuleDraft } from './RuleFormDialog';

const copy = messages.rules.proposal;

/**
 * Offers a rule made from the movement just corrected. Whoever opens it is
 * told how it ended; the correction itself is already saved.
 */
export function RuleDialog({
  description,
  proposal,
  category,
  onDeclined,
  onCreated,
}: {
  /** Of the movement just corrected. */
  description: string;
  proposal: RuleDraft;
  /** The one she has just chosen. */
  category: { id: string; name: string };
  onDeclined: () => void;
  onCreated: (outcome: RuleOutcome) => void;
}) {
  return (
    <RuleFormDialog
      wording={{ ...copy, cancel: copy.decline }}
      previewWording="offered"
      draft={proposal}
      category={category}
      above={
        <div className="corrected">
          <p className="note">{copy.corrected}</p>
          <p>
            <bdi className="clamped" title={description}>
              {description}
            </bdi>
          </p>
        </div>
      }
      onSave={createRule}
      onSaved={onCreated}
      onCancel={onDeclined}
    />
  );
}
