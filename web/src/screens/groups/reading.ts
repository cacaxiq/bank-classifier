import { createRule, listGroups, listTransactions, previewRule, type Group, type GroupAsked, type RuleInput, type RuleOutcome, type RulePreviewInput } from '../../api/client';
import { readPage } from '../pages';
import type { ShownPreview } from '../rules/RulePreviewBlock';
import type { GroupsOf, GroupsPage } from './address';

export const PAGE_SIZE = 50;
/** The most the application gives at once. */
const AT_ONCE = 200;

const asked = ({ from, to, accountId, direction }: GroupsOf) => ({ from, to, account_id: accountId, direction });

/** The page of the list or, when it is no longer there, the last one. */
export const readGroups = (at: GroupsPage) =>
  readPage((offset) => listGroups({ ...asked(at), limit: PAGE_SIZE, offset }), (at.page - 1) * PAGE_SIZE, PAGE_SIZE);

/** The movements of a group, the newest first: those its total is made of. */
export const readMovements = (of: GroupsOf, groupId: string, offset: number) =>
  readPage(
    (from) =>
      listTransactions({ ...asked(of), group_id: groupId, counted_as: 'counted', limit: PAGE_SIZE, offset: from }),
    offset,
    PAGE_SIZE,
  );

/**
 * The group of these movements, its newest ones. The list is the only place
 * that has its name and its rule. It is looked for first in the page she came
 * from; then from the largest on. Undefined when it is not there any more.
 */
export async function findGroup(at: GroupsPage, newest: readonly { id: string }[]): Promise<Group | undefined> {
  const ids = new Set(newest.map(({ id }) => id));
  const among = (items: readonly Group[]) => items.find(({ group_id }) => ids.has(group_id));
  const near = among((await readGroups(at)).items);
  if (near) {
    return near;
  }
  for (let offset = 0; ; offset += AT_ONCE) {
    const { items, total_count } = await listGroups({ ...asked(at), limit: AT_ONCE, offset });
    const found = among(items);
    if (found || items.length === 0 || offset + items.length >= total_count) {
      return found;
    }
  }
}

/** How many movements of the group these are; with a category, how many of them are in it. */
export async function countMovements(of: GroupsOf, groupId: string, categoryId?: string): Promise<number> {
  const { total_count } = await listTransactions({
    ...asked(of),
    group_id: groupId,
    counted_as: 'counted',
    category_id: categoryId,
    limit: 1,
    offset: 0,
  });
  return total_count;
}

/** A group in every month and account, because a rule goes beyond what is in sight. */
export const wholeGroup = ({ direction }: GroupsOf, groupId: string): GroupAsked => ({ group_id: groupId, direction });

/** What a rule that gives this category would do, to this group and besides it. */
export async function previewForGroup(
  group: GroupAsked,
  categoryId: string,
  input: RulePreviewInput,
): Promise<ShownPreview> {
  const [preview, count, already] = await Promise.all([
    previewRule({ ...input, group }),
    countMovements(group, group.group_id),
    countMovements(group, group.group_id, categoryId),
  ]);
  // Those of the group that the rule decides are among the ones it applies to.
  const taken = count - (preview.group_left_out_count ?? 0);
  return { ...preview, group: { count, already, others: Math.max(0, preview.applies_count - taken) } };
}

/**
 * Creates the rule. The application counts as left out also what an older
 * rule or her own hand had already put in this category; nothing is wrong with
 * those, so here they are only the ones that are somewhere else.
 */
export async function createForGroup(group: GroupAsked, rule: RuleInput): Promise<RuleOutcome> {
  const outcome = await createRule({ ...rule, group });
  if (!outcome.group_left_out_count) {
    return outcome;
  }
  const elsewhere = await Promise.all([
    countMovements(group, group.group_id),
    countMovements(group, group.group_id, rule.category_id),
  ]).then(
    ([count, there]) => count - there,
    // The rule is there: what could not be counted does not make it a failure.
    () => outcome.group_left_out_count,
  );
  return { ...outcome, group_left_out_count: elsewhere };
}
