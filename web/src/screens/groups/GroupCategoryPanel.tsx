import type { Category as CategoryOfList, Group } from '../../api/client';
import { ButtonLink } from '../../components/Button';
import { FilledText } from '../../components/FilledText';
import { Panel } from '../../components/Panel';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { movementsOfGroup, type FromGroup, type GroupsOf } from './address';
import { GroupPick } from './GroupsPanel';

const copy = messages.groups.detail;

/**
 * In which category the group is. With none, one is chosen for all of it at
 * once, also when it is only some of them that have none; otherwise each
 * movement is corrected in "Movimentos".
 */
export function GroupCategoryPanel({
  group,
  of,
  uncategorized,
  categories,
  choosing,
  backTo,
  onChoose,
}: {
  group: Group;
  of: GroupsOf;
  /** How many of its movements have no category yet, when they are in several. */
  uncategorized: number;
  categories: readonly CategoryOfList[];
  /** The one chosen, while its rule is offered. */
  choosing: string | undefined;
  /** For the way back from "Movimentos". */
  backTo: FromGroup;
  onChoose: (categoryId: string) => void;
}) {
  const kind = categories.find(({ id }) => id === group.category_id)?.kind;
  const form = group.transaction_count === 1 ? 'one' : 'other';
  const { category_id: id, category_name: name } = group;
  return (
    <Panel heading={copy.category}>
      <div className="group-category">
        {kind === 'uncategorized' ? (
          <>
            <p>{copy.none[form]}</p>
            <GroupPick group={group} categories={categories} choosing={choosing} onChoose={onChoose} />
          </>
        ) : (
          <>
            <p>
              {id === undefined ? (
                copy.mixed
              ) : (
                <FilledText
                  text={copy.same[form]}
                  values={{ category: <bdi>{name}</bdi> }}
                />
              )}
            </p>
            <ButtonLink to={movementsOfGroup(of, group.group_id)} state={backTo} variant="secondary" icon="tag">
              {copy.correct}
            </ButtonLink>
            {id === undefined && uncategorized > 0 && (
              <>
                <p>{formatCounted(uncategorized, copy.some)}</p>
                <GroupPick group={group} categories={categories} choosing={choosing} onChoose={onChoose} />
              </>
            )}
          </>
        )}
      </div>
    </Panel>
  );
}
