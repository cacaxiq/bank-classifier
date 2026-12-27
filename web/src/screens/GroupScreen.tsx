import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Navigate, useSearchParams } from 'react-router';
import { ApiFailure, listAccounts, listCategories, type Group, type RuleOutcome } from '../api/client';
import { ButtonLink } from '../components/Button';
import { Failure } from '../components/Failure';
import { Figures } from '../components/Figures';
import { focusIsLost } from '../components/focus';
import { Page } from '../components/Page';
import { EmptyState, Panel } from '../components/Panel';
import { useFocusMain } from '../components/Shell';
import { formatCount, formatMoney } from '../format';
import { messages } from '../messages';
import { useAnswer } from './answer';
import { askedBy, cameFromGroup, GROUPS_PATH, groupsAt, movementsOfGroup, type GroupsPage } from './groups/address';
import { GroupCategoryPanel } from './groups/GroupCategoryPanel';
import { GroupMovements } from './groups/GroupMovements';
import { GroupRuleDialog } from './groups/GroupRuleDialog';
import { countMovements, findGroup, PAGE_SIZE, readMovements } from './groups/reading';
import { RuleCreatedMessage } from './rules/RuleCreatedMessage';
import { monthsOf } from './transactions/LimitedTo';

const copy = messages.groups;
const SEPARATOR = ' · ';

/** Its movements were deleted. */
const isGone = (failure: unknown) => failure instanceof ApiFailure && failure.code === 'not_found';

/** One group: how much, in which category, and each of its movements. */
export function GroupScreen() {
  const [query] = useSearchParams();
  const at = useMemo(() => askedBy(query), [query]);
  return at.groupId === undefined ? (
    <Navigate to={GROUPS_PATH} replace />
  ) : (
    <TheGroup key={query.toString()} at={at} groupId={at.groupId} />
  );
}

function TheGroup({ at, groupId }: { at: GroupsPage; groupId: string }) {
  const focusMain = useFocusMain();
  const wanted = useRef(0);
  const answer = useAnswer(
    useCallback(async () => {
      const [accounts, categories, movements, newest] = await Promise.all([
        listAccounts(),
        listCategories(),
        readMovements(at, groupId, wanted.current),
        readMovements(at, groupId, 0),
      ]).catch((failure: unknown) => {
        if (isGone(failure)) {
          return [];
        }
        throw failure;
      });
      if (!accounts || !categories || !movements || !newest) {
        return 'gone';
      }
      wanted.current = movements.offset;
      const group = movements.total_count === 0 ? undefined : await findGroup(at, newest.items);
      if (movements.total_count > 0 && !group) {
        // Something changed between one answer and the other.
        throw new Error('The group is not in the list that has its movements.');
      }
      const none = categories.find(({ kind }) => kind === 'uncategorized')?.id;
      const uncategorized =
        group && group.category_id === undefined && none !== undefined ? await countMovements(at, groupId, none) : 0;
      return { accounts, categories, movements, group, uncategorized };
    }, [at, groupId]),
  );
  const { value: shown, asking, failed } = answer;
  const [offer, setOffer] = useState<{ group: Group; category: { id: string; name: string } }>();
  const [created, setCreated] = useState<RuleOutcome>();
  const name = useRef<HTMLHeadingElement>(null);
  const list = useRef<HTMLHeadingElement>(null);

  const offset = shown === 'gone' ? undefined : shown?.movements.offset;
  const shownOffset = useRef(offset);
  // Another page is read from its beginning, once it is there.
  useEffect(() => {
    const turned = shownOffset.current !== undefined && offset !== undefined && shownOffset.current !== offset;
    shownOffset.current = offset;
    if (turned) {
      list.current?.focus({ preventScroll: true });
      list.current?.closest('section')?.scrollIntoView?.({ block: 'start' });
    }
  }, [offset]);
  /** She made a rule here: until then the focus is not ours to move. */
  const acted = useRef<'now' | 'before'>(undefined);
  // What had the focus went away: the choice, or the message with its buttons.
  useEffect(() => {
    if (!offer && acted.current && (acted.current === 'now' || focusIsLost())) {
      acted.current = 'before';
      name.current?.focus({ preventScroll: true });
    }
  }, [offer, created, shown]);

  const back = (variant?: 'secondary') => (
    <ButtonLink to={groupsAt(at)} state={cameFromGroup(at, groupId)} variant={variant}>
      {copy.detail.back}
    </ButtonLink>
  );
  if (shown === 'gone') {
    return (
      <Page heading={copy.detail.title}>
        <Panel>
          <EmptyState action={back()}>{messages.transactions.list.groupGone}</EmptyState>
        </Panel>
      </Page>
    );
  }
  const group = shown?.group;
  const account = shown?.accounts.find(({ id }) => id === at.accountId)?.name;
  const waiting = <span className="skeleton" />;
  return (
    <Page
      heading={group?.name ?? created?.rule.text ?? copy.detail.title}
      headingRef={name}
      title={copy.detail.title}
      lede={
        <>
          {[copy.filter.directions[at.direction], monthsOf(at) ?? copy.filter.everyMonth].join(SEPARATOR)}
          {account !== undefined && SEPARATOR}
          <bdi>{account}</bdi>
        </>
      }
      actions={back('secondary')}
    >
      {failed && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            answer.again();
          }}
        />
      )}
      {created && (
        <div className="notice">
          <RuleCreatedMessage
            key={created.rule.id}
            outcome={created}
            toGroup={movementsOfGroup({ direction: at.direction }, groupId)}
            onUndone={() => {
              // The button pressed is about to go away.
              name.current?.focus();
              answer.again();
            }}
            onClose={() => setCreated(undefined)}
          />
        </div>
      )}
      {shown && !group && (
        <Panel>
          <EmptyState>{copy.detail.nothing}</EmptyState>
        </Panel>
      )}
      {(group || (!shown && asking)) && (
        <>
          <Figures
            figures={[
              {
                label: copy.detail.total[at.direction],
                value: group ? formatMoney(group.total_cents) : waiting,
                featured: true,
              },
              { label: copy.detail.transactions, value: group ? formatCount(group.transaction_count) : waiting },
              { label: copy.detail.average, value: group ? formatMoney(group.average_cents) : waiting },
            ]}
          />
          {group && shown && (
            <GroupCategoryPanel
              group={group}
              of={at}
              uncategorized={shown.uncategorized}
              categories={shown.categories}
              choosing={offer?.category.id}
              backTo={cameFromGroup(at, groupId)}
              onChoose={(categoryId) =>
                setOffer({ group, category: shown.categories.find(({ id }) => id === categoryId)! })
              }
            />
          )}
          <GroupMovements
            page={shown?.movements}
            limit={PAGE_SIZE}
            mixed={group !== undefined && group.category_id === undefined}
            refreshing={asking}
            headingRef={list}
            onOffset={(next) => {
              wanted.current = next;
              answer.again();
            }}
          />
        </>
      )}
      {offer && (
        <GroupRuleDialog
          group={offer.group}
          of={at}
          category={offer.category}
          onDeclined={() => setOffer(undefined)}
          onGone={() => {
            acted.current = 'now';
            setOffer(undefined);
            answer.again();
          }}
          onCreated={(outcome) => {
            acted.current = 'now';
            setOffer(undefined);
            setCreated(outcome);
            answer.again();
          }}
        />
      )}
    </Page>
  );
}
