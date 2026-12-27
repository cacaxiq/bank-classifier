import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useLocation, useNavigate, useSearchParams } from 'react-router';
import {
  ApiFailure,
  correctCategory,
  getSummary,
  listAccounts,
  listCategories,
  listTransactions,
  type Account,
  type Category,
  type RuleOutcome,
  type Transaction,
  type TransactionOrder,
} from '../api/client';
import { ButtonLink } from '../components/Button';
import { Failure } from '../components/Failure';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { EmptyState, Panel } from '../components/Panel';
import { useFocusMain } from '../components/Shell';
import { messages } from '../messages';
import { useAnswer } from './answer';
import { RuleCreatedMessage } from './rules/RuleCreatedMessage';
import { RuleDialog } from './rules/RuleDialog';
import type { RuleDraft } from './rules/RuleFormDialog';
import { AccountFilter } from './transactions/AccountFilter';
import {
  dependsOnCategory,
  isBehindFigure,
  isSameButAccount,
  isSameList,
  limitsOf,
  movementsOf,
  type Limits,
} from './transactions/address';
import { SummaryPanel } from './transactions/SummaryPanel';
import { TransactionsPanel, type ListedPage, type PanelHandle } from './transactions/TransactionsPanel';
import {
  goBack,
  goOn,
  PAGE_SIZE,
  readAgain as readPageAgain,
  startList,
  type Change,
  type ListKey,
  type Read,
  type Reason,
  type WalkedPage,
} from './transactions/walk';

const copy = messages.transactions;

/** A correction already saved, whose rule is still to be offered. */
type Offer = { transaction: Transaction; proposal: RuleDraft };

/** The most repeated first: one rule for each of them does the most. */
const FIRST_ORDER: TransactionOrder = 'most_repeated';

type Wanted = {
  limits: Limits;
  order: TransactionOrder;
  /** Where she goes from the page shown; without it, the same page is read again. */
  turn?: Turn;
};
const TURNS = { next: goOn, previous: goBack };
type Turn = keyof typeof TURNS;

/** Whether the page is of this list, and not of other limits or in another order. */
const isOf = (page: ListKey, list: ListKey) => isSameList(page, list) && page.order === list.order;

/** What the list of a group that is no longer there has. */
const NOTHING = { items: [], total_count: 0, sum_cents: 0 };

/** Whether a card has movements: until then its purchases are not here. */
const cardPurchasesOf = (accounts: readonly Account[]) =>
  accounts.some(({ type, transaction_count }) => type === 'credit_card' && transaction_count > 0) ? 'there' : 'missing';

/** Something she did in a row that was not done. */
type Refusal = 'notSaved' | 'notOffered' | 'gone' | 'categoryGone';
/** The rule just created, and the movement it began with. */
type Created = {
  outcome: RuleOutcome;
  corrected: Transaction;
  /** She has corrected another movement since, and made no rule of it. */
  earlier: boolean;
};

/** Where the money went: the totals of everything imported, then each movement. */
export function TransactionsScreen() {
  const focusMain = useFocusMain();
  const [address] = useSearchParams();
  const navigate = useNavigate();
  const { key: visit } = useLocation();
  const limits = useMemo(() => limitsOf(address), [address]);
  const { categoryId, accountId } = limits;
  /** The totals speak of everything: beside a month they would be taken for those of the month. */
  const behindFigure = isBehindFigure(limits);
  const accounts = useAnswer(listAccounts);
  const summary = useAnswer(
    useCallback(
      async () => (behindFigure ? undefined : { ...(await getSummary({ account_id: accountId })), accountId }),
      [accountId, behindFigure],
    ),
  );
  /** The last question about them, for the list, which has to know what is uncategorized. */
  const categoriesAsked = useRef<Promise<readonly Category[]>>(undefined);
  const categories = useAnswer(useCallback(() => (categoriesAsked.current = listCategories()), []));
  /** The list asked for, and where in it. */
  const wanted = useRef<Wanted>({ limits, order: FIRST_ORDER });
  const [order, setOrder] = useState(FIRST_ORDER);
  /** Everything she changed, in order: each page knows how much of it came before. */
  const changes = useRef<Change[]>([]);
  const shown = useRef<ListedPage>(undefined);
  const [takenBack, setTakenBack] = useState<Reason>();
  const { again: readTotals } = summary;
  const page = useAnswer(
    useCallback(async (): Promise<ListedPage> => {
      if (!isSameButAccount(wanted.current.limits, limits)) {
        wanted.current = { limits, order: FIRST_ORDER };
        setOrder(FIRST_ORDER);
        setTakenBack(undefined);
      } else if (wanted.current.limits.accountId !== limits.accountId) {
        wanted.current = { ...wanted.current, limits, turn: undefined };
        setTakenBack(undefined);
      }
      const asked = wanted.current;
      // Without the categories the list is still shown, the newest first.
      const known = categoryId === undefined ? [] : await categoriesAsked.current!.catch(() => []);
      const uncategorized = known.some(({ id, kind }) => id === categoryId && kind === 'uncategorized');
      const list: ListKey = { ...limits, order: uncategorized ? asked.order : undefined };
      const read: Read = (offset, limit) =>
        listTransactions({
          limit,
          offset,
          category_id: limits.categoryId,
          account_id: limits.accountId,
          from: limits.from,
          to: limits.to,
          direction: limits.direction,
          counted_as: limits.countedAs,
          fixed_commitment: limits.fixedCommitment,
          group_id: limits.groupId,
          order: list.order,
        });
      const before = shown.current;
      const asOf = changes.current.length;
      const same = before && !before.groupGone && isOf(before, list) ? before : undefined;
      const go = asked.turn ? TURNS[asked.turn] : readPageAgain;
      let groupGone = false;
      const page: WalkedPage = await (
        same ? go(read, same, changes.current.slice(same.asOf)) : startList(read)
      ).catch((failure: unknown) => {
        if (limits.groupId === undefined || !(failure instanceof ApiFailure) || failure.code !== 'not_found') {
          throw failure;
        }
        groupGone = true;
        return startList(async () => NOTHING);
      });
      if (asked === wanted.current) {
        wanted.current = { ...asked, turn: undefined };
        if (page.takenBack) {
          setTakenBack(page.takenBack);
          readTotals();
        }
      }
      // The name stays while she works on the list, whatever leaves it.
      const groupName =
        limits.groupId === undefined ? undefined : (same?.groupName ?? page.items[0]?.description);
      return { ...page, ...list, asOf, groupName, groupGone };
    }, [categoryId, limits, readTotals]),
  );
  useEffect(() => {
    shown.current = page.value;
  }, [page.value]);
  const panel = useRef<PanelHandle>(null);

  const [saving, setSaving] = useState<Readonly<Record<string, string>>>({});
  const [refused, setRefused] = useState<Refusal>();
  /** The corrections whose rule is still to be offered: the first is open. */
  const [corrections, setCorrections] = useState<readonly Offer[]>([]);
  const [created, setCreated] = useState<Created>();
  const [offered] = corrections;

  const uncategorized = categories.value?.find(({ kind }) => kind === 'uncategorized');
  const isOfAccount = summary.value?.accountId === accountId;
  const isUncategorizedList = categoryId !== undefined && categoryId === uncategorized?.id;

  function readAgain() {
    // A page she was turning to and that did not arrive is not the one shown.
    wanted.current = { ...wanted.current, turn: undefined };
    page.again();
    summary.again();
  }
  /** Stores the category, in the row too. Answers with the rule to offer. */
  async function store(id: string, chosen: string) {
    // From the moment it is sent: a page read meanwhile can have it already.
    changes.current.push('other');
    const correction = await correctCategory(id, chosen);
    const { transaction } = correction;
    // The row changes at once, and stays if the new reading fails.
    page.update((last) => ({ ...last, items: last.items.map((item) => (item.id === id ? transaction : item)) }));
    setCreated((last) => last && (last.corrected.id === id ? { ...last, corrected: transaction } : last));
    const row = shown.current?.items.find((item) => item.id === id);
    if (categoryId !== undefined) {
      changes.current.push(
        row?.category_id === chosen ? 'other' : categoryId === chosen ? 'returned' : { left: id },
      );
    } else {
      // One that is not in sight can come back to what a total counts.
      changes.current.push(!row && dependsOnCategory(limits) ? 'returned' : 'other');
    }
    readAgain();
    return correction;
  }
  /** The category it already has only brings the rule to offer. */
  async function correct({ id, category_id: before }: Transaction, chosen: string) {
    setRefused(undefined);
    setSaving((others) => ({ ...others, [id]: chosen }));
    try {
      const { transaction, rule_proposal: proposal } = await store(id, chosen);
      // What goes back to having no category teaches nothing.
      if (proposal) {
        setCorrections((others) => [...others, { transaction, proposal }]);
      } else {
        endWithoutRule(id);
      }
    } catch (failure) {
      if (failure instanceof ApiFailure && failure.code === 'not_found') {
        // The movement or the category: only the categories can tell.
        const known = await listCategories().catch(() => undefined);
        if (known && !known.some((category) => category.id === chosen)) {
          categories.update(() => known);
          setRefused('categoryGone');
        } else {
          setRefused('gone');
          readAgain();
        }
      } else {
        setRefused(chosen === before ? 'notOffered' : 'notSaved');
      }
    } finally {
      setSaving((all) => Object.fromEntries(Object.entries(all).filter(([movement]) => movement !== id)));
    }
  }
  /** The message of a rule is not about the correction that came after it. */
  function endWithoutRule(movementId: string) {
    setCreated((last) => last && { ...last, earlier: last.earlier || last.corrected.id !== movementId });
  }
  function closeOffer({ transaction }: Offer, outcome?: RuleOutcome) {
    // Those that waited have numbers from before this one: they ask for new ones.
    setCorrections(([, ...others]) =>
      others.map((offer) => ({ ...offer, proposal: { ...offer.proposal, preview: undefined } })),
    );
    if (outcome) {
      setCreated({ outcome, corrected: transaction, earlier: false });
      changes.current.push(isUncategorizedList ? 'taken' : dependsOnCategory(limits) ? 'returned' : 'other');
      readAgain();
    } else {
      endWithoutRule(transaction.id);
      readAgain();
    }
  }

  const importFile = (
    <ButtonLink to="/importar" icon="upload">
      {copy.import}
    </ButtonLink>
  );
  const all = isSameList(limits, {});
  if (all && page.value?.total_count === 0 && isOf(page.value, {})) {
    return (
      <Page heading={copy.title}>
        <Panel>
          <EmptyState action={importFile}>{copy.empty}</EmptyState>
        </Panel>
      </Page>
    );
  }
  return (
    <Page heading={copy.title} actions={importFile}>
      {(summary.failed || categories.failed || accounts.failed || (page.failed && !page.value)) && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            const unread = [summary, categories, accounts, page].filter(({ failed }) => failed);
            unread.forEach(({ again }) => again());
            // Read without knowing the categories, the list has no order to choose.
            if (categoryId !== undefined && categories.failed && !page.failed) {
              page.again();
            }
          }}
        />
      )}
      {accounts.value && (
        <AccountFilter
          accounts={accounts.value}
          accountId={accountId}
          onChoose={(chosen) => void navigate(movementsOf({ ...limits, accountId: chosen }))}
        />
      )}
      {/* Totals of another account are not left there when the new ones do not come. */}
      {!behindFigure && (summary.asking || (summary.value && isOfAccount)) && (
        <SummaryPanel
          summary={summary.value}
          accountId={accountId}
          refreshing={summary.value && !isOfAccount}
          cardPurchases={accounts.value && cardPurchasesOf(accounts.value)}
        />
      )}
      {(page.value || page.asking) && (
        <TransactionsPanel
          page={page.value}
          limit={PAGE_SIZE}
          limits={limits}
          accounts={accounts.value}
          visit={visit}
          order={order}
          handle={panel}
          categories={categories.value}
          saving={saving}
          asking={page.asking}
          failed={page.failed}
          covered={offered !== undefined}
          notice={
            (refused || created || takenBack) && (
              <>
                {refused && (
                  <Message kind={refused === 'gone' || refused === 'categoryGone' ? 'warning' : 'danger'} onClose={() => setRefused(undefined)}>
                    <p>{copy.category[refused]}</p>
                  </Message>
                )}
                {takenBack && (
                  <Message kind="info" onClose={() => setTakenBack(undefined)}>
                    <p>{copy.takenBack[takenBack]}</p>
                  </Message>
                )}
                {created && (
                  // A new one is a new message, announced even when it says the same.
                  <RuleCreatedMessage
                    key={created.outcome.rule.id}
                    outcome={created.outcome}
                    earlier={created.earlier}
                    corrected={created.corrected}
                    uncategorizedName={uncategorized?.name}
                    onUndoing={() => changes.current.push('other')}
                    onUndone={() => {
                      // The button pressed is about to go away.
                      panel.current?.focusHeading();
                      changes.current.push(dependsOnCategory(limits) ? 'returned' : 'other');
                      readAgain();
                    }}
                    onGiveBack={async () => {
                      await store(created.corrected.id, uncategorized!.id);
                      panel.current?.focusHeading();
                    }}
                    onGone={() => {
                      panel.current?.focusHeading();
                      readAgain();
                    }}
                    onClose={() => setCreated(undefined)}
                  />
                )}
              </>
            )
          }
          onCorrect={correct}
          onRetry={page.again}
          onTurn={(turn) => {
            setTakenBack(undefined);
            wanted.current = { ...wanted.current, turn };
            page.again();
          }}
          onAskRule={(movement) => void correct(movement, movement.category_id)}
          onOrder={(chosen) => {
            setOrder(chosen);
            setTakenBack(undefined);
            wanted.current = { limits, order: chosen };
            page.again();
          }}
        />
      )}
      {offered && (
        <RuleDialog
          key={offered.transaction.id}
          description={offered.transaction.description}
          proposal={offered.proposal}
          category={{ id: offered.transaction.category_id, name: offered.transaction.category_name }}
          onDeclined={() => closeOffer(offered)}
          onCreated={(outcome) => closeOffer(offered, outcome)}
        />
      )}
    </Page>
  );
}
