import { useState } from 'react';
import type { Group, RuleOutcome } from '../../api/client';
import { messages } from '../../messages';
import { RuleFormDialog } from '../rules/RuleFormDialog';
import type { GroupsOf } from './address';
import { createForGroup, previewForGroup, wholeGroup } from './reading';

const { proposal } = messages.rules;
const copy = messages.groups.rule;

/**
 * Offers the rule that gives a whole group its category. Nothing was changed
 * before it opens, and nothing changes when she says no.
 */
export function GroupRuleDialog({
  group,
  of,
  category,
  onDeclined,
  onCreated,
  onGone,
}: {
  group: Group;
  /** What the groups in sight are of: the rule goes beyond it. */
  of: GroupsOf;
  /** The one she has just chosen. */
  category: { id: string; name: string };
  onDeclined: () => void;
  onCreated: (outcome: RuleOutcome) => void;
  /** Its movements were deleted meanwhile: no rule was created. */
  onGone: () => void;
}) {
  // One for as long as it is open: a new one would move her in the text.
  const [draft] = useState({ text: group.rule_text, direction: of.direction });
  const whole = wholeGroup(of, group.group_id);
  const limited = of.from !== undefined || of.to !== undefined || of.accountId !== undefined;
  return (
    <RuleFormDialog
      wording={{ ...proposal, cancel: proposal.decline }}
      previewWording="new"
      draft={draft}
      category={category}
      above={
        <>
          <div className="corrected">
            <p className="note">{copy.group}</p>
            <p>
              <bdi className="clamped" title={group.name}>
                {group.name}
              </bdi>
            </p>
          </div>
          {limited && <p className="note">{copy.beyond}</p>}
        </>
      }
      onPreview={(input) => previewForGroup(whole, category.id, input)}
      onSave={(rule) => createForGroup(whole, rule)}
      onSaved={onCreated}
      onCancel={onDeclined}
      onGone={onGone}
    />
  );
}
