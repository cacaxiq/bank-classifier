import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useLocation, useNavigate, useSearchParams } from 'react-router';
import { listAccounts, listCategories, listMonths, type Group, type RuleOutcome } from '../api/client';
import { ButtonLink } from '../components/Button';
import { Failure } from '../components/Failure';
import { focusInSight, focusIsLost, restOnHeading } from '../components/focus';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { EmptyState, Panel } from '../components/Panel';
import { useFocusMain } from '../components/Shell';
import { fillText, formatCounted } from '../format';
import { messages } from '../messages';
import { Announced } from './Announced';
import { useAnswer } from './answer';
import { askedBy, groupAt, groupBefore, groupsAt, type GroupsOf } from './groups/address';
import { GroupRuleDialog } from './groups/GroupRuleDialog';
import { GroupsFilter } from './groups/GroupsFilter';
import { GroupsPanel } from './groups/GroupsPanel';
import { PAGE_SIZE, readGroups } from './groups/reading';
import { RuleCreatedMessage } from './rules/RuleCreatedMessage';
import { importInto } from './transactions/address';
import { monthsOf } from './transactions/LimitedTo';

const copy = messages.groups;

/** The category chosen for a group, whose rule is offered. */
type Offer = { group: Group; category: { id: string; name: string } };

/** Which places take most of the money, and whether each is in its category. */
export function GroupsScreen() {
  const focusMain = useFocusMain();
  const navigate = useNavigate();
  const [query] = useSearchParams();
  const { state: visit } = useLocation();
  const at = useMemo(() => askedBy(query), [query]);

  const answer = useAnswer(
    useCallback(async () => {
      const [accounts, categories, { months }, page] = await Promise.all([
        listAccounts(),
        listCategories(),
        listMonths({ account_id: at.accountId }),
        readGroups(at),
      ]);
      return { at, accounts, categories, months, page };
    }, [at]),
  );
  const { value: shown, asking, failed } = answer;
  const [asRange, setAsRange] = useState(false);
  const [offer, setOffer] = useState<Offer>();
  /** The rule just created, and where its group is; or that the group was gone. */
  const [created, setCreated] = useState<{ outcome: RuleOutcome; toGroup: string } | 'gone'>();

  const heading = useRef<HTMLHeadingElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const partOf = (mark: 'group' | 'choice', id: string) =>
    list.current?.querySelector<HTMLElement>(`[data-${mark}="${CSS.escape(id)}"]`);
  /** The group she worked on, and what of it takes the focus once the dialog has closed. */
  const place = useRef<{ id: string; focus?: 'group' | 'choice' }>(undefined);

  // Another page of the same list is read from its beginning, once it is there.
  const pageShown = useRef(shown);
  useEffect(() => {
    const before = pageShown.current;
    pageShown.current = shown;
    if (before && shown && before.at.page !== shown.at.page && groupsAt({ ...before.at, page: 1 }) === groupsAt({ ...shown.at, page: 1 })) {
      place.current = undefined;
      heading.current?.focus({ preventScroll: true });
      heading.current?.closest('section')?.scrollIntoView?.({ block: 'start' });
    }
  }, [shown]);
  // Back from a group: she goes on from its row.
  const cameFrom = useRef(groupBefore(visit)?.id);
  useEffect(() => {
    if (shown && cameFrom.current !== undefined) {
      focusInSight(partOf('group', cameFrom.current));
      cameFrom.current = undefined;
    }
  }, [shown]);
  useEffect(() => {
    if (offer || !place.current) {
      return;
    }
    const { id, focus } = place.current;
    if (focus) {
      place.current = { id };
      partOf(focus, id)?.focus({ preventScroll: true });
    }
    if (focusIsLost()) {
      restOnHeading(heading.current, () => partOf('group', id));
    }
  }, [offer, created, shown]);

  const show = (change: Partial<GroupsOf>, range = asRange) => {
    setAsRange(range);
    void navigate(groupsAt({ ...at, page: 1, ...change }));
  };
  function closeOffer(outcome?: RuleOutcome | 'gone') {
    const { group_id: id } = offer!.group;
    place.current = { id, focus: outcome ? 'group' : 'choice' };
    setOffer(undefined);
    if (outcome) {
      // The rule is of every month and account, and so is what it left out.
      const toGroup = groupAt({ direction: shown!.at.direction, page: 1 }, id);
      setCreated(outcome === 'gone' ? 'gone' : { outcome, toGroup });
      answer.again();
    }
  }

  const importFile = (
    <ButtonLink to={importInto(at.accountId)} icon="upload">
      {messages.transactions.import}
    </ButtonLink>
  );
  const nothingYet = shown && shown.months.length === 0;
  if (nothingYet && shown.at.accountId === undefined && at.accountId === undefined && !failed) {
    return (
      <Page heading={copy.title}>
        <Panel>
          <EmptyState action={importFile}>{messages.transactions.empty}</EmptyState>
        </Panel>
      </Page>
    );
  }
  /** What was asked did not come: what is there is of something else. */
  const stale = failed && shown !== undefined && shown.at !== at;
  const said =
    shown &&
    fillText(copy.shown, {
      what: [
        copy.filter.directions[shown.at.direction],
        monthsOf(shown.at) ?? copy.filter.everyMonth,
        shown.accounts.find(({ id }) => id === shown.at.accountId)?.name,
      ]
        .filter(Boolean)
        .join(', '),
      count: shown.page.total_count === 0 ? copy.list.empty : formatCounted(shown.page.total_count, copy.list.count),
    });
  return (
    <Page heading={copy.title} lede={copy.lede}>
      {shown && (
        <GroupsFilter
          of={at}
          asRange={asRange}
          months={shown.months}
          accounts={shown.accounts}
          onChange={show}
        />
      )}
      <Announced text={said} />
      {failed && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            answer.again();
          }}
        />
      )}
      {!stale && (shown || asking) && (
        <GroupsPanel
          at={shown?.at ?? at}
          page={shown?.page}
          limit={PAGE_SIZE}
          categories={shown?.categories ?? []}
          choosing={offer && { groupId: offer.group.group_id, categoryId: offer.category.id }}
          refreshing={asking}
          headingRef={heading}
          listRef={list}
          emptyAccount={nothingYet ? importFile : undefined}
          notice={
            created === 'gone' ? (
              <Message kind="info" title={messages.transactions.list.groupGone} onClose={() => setCreated(undefined)} />
            ) : created && (
              <RuleCreatedMessage
                key={created.outcome.rule.id}
                outcome={created.outcome}
                toGroup={created.toGroup}
                onUndone={() => {
                  // The button pressed is about to go away.
                  restOnHeading(heading.current, () => place.current && partOf('group', place.current.id));
                  answer.again();
                }}
                onClose={() => setCreated(undefined)}
              />
            )
          }
          onChoose={(group, categoryId) =>
            setOffer({ group, category: shown!.categories.find(({ id }) => id === categoryId)! })
          }
          onOffset={(offset) => void navigate(groupsAt({ ...at, page: offset / PAGE_SIZE + 1 }))}
        />
      )}
      {offer && shown && (
        <GroupRuleDialog
          key={offer.group.group_id}
          group={offer.group}
          of={shown.at}
          category={offer.category}
          onDeclined={() => closeOffer()}
          onCreated={closeOffer}
          onGone={() => closeOffer('gone')}
        />
      )}
    </Page>
  );
}
