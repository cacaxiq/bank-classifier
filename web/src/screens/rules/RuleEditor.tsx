import { changeRule, createRule, type Category, type Rule, type RuleInput, type RuleOutcome } from '../../api/client';
import { messages } from '../../messages';
import { RuleFormDialog, type RuleDraft } from './RuleFormDialog';

const copy = messages.rules.form;

const NEW: RuleDraft = { text: '', direction: 'both' };

/** A rule written from nothing, or one that changes and keeps its age. */
export function RuleEditor({
  rule,
  categories,
  onSaved,
  onCancel,
  onGone,
}: {
  /** The one that changes; without it a new one is created. */
  rule?: Rule;
  categories: readonly Category[];
  onSaved: (outcome: RuleOutcome) => void;
  onCancel: () => void;
  onGone: () => void;
}) {
  return (
    <RuleFormDialog
      wording={{ ...copy, title: rule ? copy.change : copy.new }}
      previewWording={rule ? 'changed' : 'new'}
      draft={rule ?? NEW}
      category={rule && { id: rule.category_id, name: rule.category_name }}
      categories={categories}
      ruleId={rule?.id}
      decidedCount={rule?.decided_count}
      onSave={(input: RuleInput) => (rule ? changeRule(rule.id, input) : createRule(input))}
      onSaved={onSaved}
      onCancel={onCancel}
      onGone={rule && onGone}
    />
  );
}
