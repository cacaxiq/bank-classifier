import { useCallback, useEffect, useRef, useState } from 'react';
import { useSearchParams } from 'react-router';
import {
  ApiFailure,
  correctCategory,
  getSummary,
  listCategories,
  listTransactions,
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
import { readPage } from './pages';
import { RuleCreatedMessage } from './rules/RuleCreatedMessage';
import { RuleDialog } from './rules/RuleDialog';
import type { RuleDraft } from './rules/RuleFormDialog';
import { CATEGORY_PARAMETER } from './transactions/address';
import { SummaryPanel } from './transactions/SummaryPanel';
import { TransactionsPanel, type PanelHandle } from './transactions/TransactionsPanel';
import {
  NO_CHANGES,
  PAGE_SIZE,
  readAgain as readPageAgain,
  turnPage,
  type Changes,
  type Read,
  type Reason,
  type ShownPage,
} from './transactions/walk';

const copy = messages.transactions;

/** A correction already saved, whose rule is still to be offered. */
type Offer = { transaction: Transaction; proposal: RuleDraft };

/** The most repeated first: one rule for each of them does the most. */
const FIRST_ORDER: TransactionOrder = 'most_repeated';

type Wanted = {
  offset: number;
  categoryId: string | undefined;
  order: TransactionOrder;
  /** She goes from the page shown to this one; otherwise it is the same one, read again. */
  turning?: boolean;
};
/** Something she did in a row that was not done. */
type Refusal = 'notSaved' | 'notOffered' | 'gone';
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
  const categoryId = address.get(CATEGORY_PARAMETER) ?? undefined;
  const summary = useAnswer(getSummary);
  /** The last question about them, for the list, which has to know what is uncategorized. */
  const categoriesAsked = useRef<Promise<readonly Category[]>>(undefined);
  const categories = useAnswer(useCallback(() => (categoriesAsked.current = listCategories()), []));
  /** The page asked for; another category starts at its first. */
  const wanted = useRef<Wanted>({ offset: 0, categoryId, order: FIRST_ORDER });
  const [order, setOrder] = useState(FIRST_ORDER);
  /** What she changed since the page shown was read, and that page. */
  const changes = useRef<Changes>(NO_CHANGES);
  const shown = useRef<ShownPage>(undefined);
  const [startedAgain, setStartedAgain] = useState<Reason>();
  const { again: readTotals } = summary;
  const page = useAnswer(
    useCallback(async () => {
      if (wanted.current.categoryId !== categoryId) {
        wanted.current = { offset: 0, categoryId, order: FIRST_ORDER };
        setOrder(FIRST_ORDER);
        changes.current = NO_CHANGES;
      }
      const asked = wanted.current;
      // Without the categories the list is still shown, the newest first.
      const known = categoryId === undefined ? [] : await categoriesAsked.current!.catch(() => []);
      const uncategorized = known.some(({ id, kind }) => id === categoryId && kind === 'uncategorized');
      const by = uncategorized ? asked.order : undefined;
      const read: Read = (offset, limit) => listTransactions({ limit, offset, category_id: categoryId, order: by });
      const before = shown.current;
      const made = changes.current;
      let page: Omit<ShownPage, 'categoryId' | 'order'>;
      if (!before || before.categoryId !== categoryId || before.order !== by) {
        page = await readPage((from) => read(from, PAGE_SIZE), asked.offset, PAGE_SIZE);
      } else if (asked.turning) {
        page = await turnPage(read, before, made, asked.offset);
      } else {
        page = await readPageAgain(read, before, made);
      }
      const answer: ShownPage = { ...page, categoryId, order: by };
      if (asked === wanted.current && made === changes.current) {
        wanted.current = { offset: answer.offset, categoryId, order: asked.order };
        changes.current = NO_CHANGES;
        if (answer.restarted) {
          setStartedAgain(answer.restarted.reason);
          readTotals();
        }
      }
      return answer;
    }, [categoryId, readTotals]),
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
  const isUncategorizedList = categoryId !== undefined && categoryId === uncategorized?.id;

  /** After something she did: `made` is what it changed in this list. */
  function readAgain(made?: Changes) {
    if (made) {
      changes.current = {
        left: new Set([...changes.current.left, ...made.left]),
        taken: changes.current.taken + made.taken,
        returned: changes.current.returned || made.returned,
      };
    }
    // A page she was turning to and that did not arrive is not the one shown.
    wanted.current = { ...wanted.current, offset: page.value?.offset ?? 0, turning: false };
    page.again();
    summary.again();
  }
  /** Stores the category, in the row too. Answers with the rule to offer. */
  async function store(id: string, chosen: string) {
    const correction = await correctCategory(id, chosen);
    const { transaction } = correction;
    // The row changes at once, and stays if the new reading fails.
    page.update((last) => ({ ...last, items: last.items.map((item) => (item.id === id ? transaction : item)) }));
    setCreated((last) => last && (last.corrected.id === id ? { ...last, corrected: transaction } : last));
    const inList = categoryId === undefined ? undefined : categoryId === chosen;
    const wasShown = shown.current?.items.some((item) => item.id === id) ?? false;
    readAgain({
      left: new Set(inList === false && wasShown ? [id] : []),
      taken: 0,
      returned: inList === true && !wasShown,
    });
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
        setRefused('gone');
        readAgain();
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
      readAgain({
        left: new Set(),
        taken: isUncategorizedList ? outcome.changed_count : 0,
        returned: categoryId === outcome.rule.category_id && outcome.changed_count > 0,
      });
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
  if (page.value?.total_count === 0 && page.value.categoryId === undefined && categoryId === undefined) {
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
      {(summary.failed || categories.failed || (page.failed && !page.value)) && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            const unread = [summary, categories, page].filter(({ failed }) => failed);
            unread.forEach(({ again }) => again());
            // Read without knowing the categories, the list has no order to choose.
            if (categoryId !== undefined && categories.failed && !page.failed) {
              page.again();
            }
          }}
        />
      )}
      {(summary.value || summary.asking) && <SummaryPanel summary={summary.value} />}
      {(page.value || page.asking) && (
        <TransactionsPanel
          page={page.value}
          limit={PAGE_SIZE}
          categoryId={categoryId}
          order={order}
          handle={panel}
          categories={categories.value}
          saving={saving}
          asking={page.asking}
          failed={page.failed}
          covered={offered !== undefined}
          notice={
            (refused || created || startedAgain) && (
              <>
                {refused && (
                  <Message kind={refused === 'gone' ? 'warning' : 'danger'} onClose={() => setRefused(undefined)}>
                    <p>{copy.category[refused]}</p>
                  </Message>
                )}
                {startedAgain && (
                  <Message kind="info" onClose={() => setStartedAgain(undefined)}>
                    <p>{copy.startedAgain[startedAgain]}</p>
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
                    onUndone={(changed) => {
                      // The button pressed is about to go away.
                      panel.current?.focusHeading();
                      readAgain({ left: new Set(), taken: 0, returned: changed > 0 && categoryId !== undefined });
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
          onOffset={(offset) => {
            setStartedAgain(undefined);
            wanted.current = { ...wanted.current, offset, turning: true };
            page.again();
          }}
          onAskRule={(movement) => void correct(movement, movement.category_id)}
          onOrder={(chosen) => {
            setOrder(chosen);
            setStartedAgain(undefined);
            changes.current = NO_CHANGES;
            wanted.current = { offset: 0, categoryId, order: chosen };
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
