import { useCallback, useRef, useState } from 'react';
import { useSearchParams } from 'react-router';
import {
  correctCategory,
  getSummary,
  listCategories,
  listTransactions,
  type RuleOutcome,
  type Transaction,
  type TransactionPage,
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
import { RuleDialog, type OfferedRule } from './rules/RuleDialog';
import { CATEGORY_PARAMETER } from './transactions/address';
import { SummaryPanel } from './transactions/SummaryPanel';
import { TransactionsPanel } from './transactions/TransactionsPanel';

const copy = messages.transactions;

const PAGE_SIZE = 50;

/** A correction already saved, whose rule is still to be offered. */
type Offer = { transaction: Transaction; proposal: OfferedRule };

type ReadPage = TransactionPage & { offset: number; categoryId?: string };

/** The page asked for or, when it is no longer there, the last one. */
async function readPage(offset: number, categoryId: string | undefined): Promise<ReadPage> {
  const answer = await listTransactions({ limit: PAGE_SIZE, offset, category_id: categoryId });
  const { total_count } = answer;
  if (total_count > 0 && offset >= total_count) {
    return readPage(Math.floor((total_count - 1) / PAGE_SIZE) * PAGE_SIZE, categoryId);
  }
  return { ...answer, offset, categoryId };
}

/** Where the money went: the totals of everything imported, then each movement. */
export function TransactionsScreen() {
  const focusMain = useFocusMain();
  const [address] = useSearchParams();
  const categoryId = address.get(CATEGORY_PARAMETER) ?? undefined;
  const summary = useAnswer(getSummary);
  const categories = useAnswer(listCategories);
  /** The page asked for; another category starts at its first. */
  const wanted = useRef({ offset: 0, categoryId });
  const page = useAnswer(
    useCallback(async () => {
      if (wanted.current.categoryId !== categoryId) {
        wanted.current = { offset: 0, categoryId };
      }
      const asked = wanted.current;
      const answer = await readPage(asked.offset, categoryId);
      if (asked === wanted.current) {
        wanted.current = { offset: answer.offset, categoryId };
      }
      return answer;
    }, [categoryId]),
  );

  const [saving, setSaving] = useState<Readonly<Record<string, string>>>({});
  const [notSaved, setNotSaved] = useState(false);
  /** The corrections whose rule is still to be offered: the first is open. */
  const [corrections, setCorrections] = useState<readonly Offer[]>([]);
  const [created, setCreated] = useState<RuleOutcome>();
  const [offered] = corrections;

  function readAgain() {
    page.again();
    summary.again();
  }
  async function correct({ id }: Transaction, chosen: string) {
    setNotSaved(false);
    setSaving((others) => ({ ...others, [id]: chosen }));
    try {
      const correction = await correctCategory(id, chosen);
      // The row changes at once, and stays if the new reading fails.
      page.update((last) => ({
        ...last,
        items: last.items.map((item) => (item.id === id ? correction.transaction : item)),
      }));
      const { transaction, rule_proposal: proposal } = correction;
      // What goes back to having no category teaches nothing.
      if (proposal) {
        setCorrections((others) => [...others, { transaction, proposal }]);
      }
      readAgain();
    } catch {
      setNotSaved(true);
    } finally {
      setSaving((all) => Object.fromEntries(Object.entries(all).filter(([movement]) => movement !== id)));
    }
  }
  function closeOffer(outcome?: RuleOutcome) {
    // Those that waited have numbers from before this one: they ask for new ones.
    setCorrections(([, ...others]) =>
      others.map(({ transaction, proposal }) => ({ transaction, proposal: { ...proposal, preview: undefined } })),
    );
    if (outcome) {
      setCreated(outcome);
    }
    readAgain();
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
            [summary, categories, page].filter(({ failed }) => failed).forEach(({ again }) => again());
          }}
        />
      )}
      {(summary.value || summary.asking) && <SummaryPanel summary={summary.value} />}
      {(page.value || page.asking) && (
        <TransactionsPanel
          page={page.value}
          limit={PAGE_SIZE}
          categoryId={categoryId}
          categories={categories.value}
          saving={saving}
          asking={page.asking}
          failed={page.failed}
          covered={offered !== undefined}
          notice={
            (notSaved || created) && (
              <>
                {notSaved && (
                  <Message kind="danger" onClose={() => setNotSaved(false)}>
                    <p>{copy.category.notSaved}</p>
                  </Message>
                )}
                {created && (
                  // A new one is a new message, announced even when it says the same.
                  <RuleCreatedMessage key={created.rule.id} outcome={created} onClose={() => setCreated(undefined)} />
                )}
              </>
            )
          }
          onCorrect={correct}
          onRetry={page.again}
          onOffset={(offset) => {
            wanted.current = { offset, categoryId };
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
          onDeclined={() => closeOffer()}
          onCreated={closeOffer}
        />
      )}
    </Page>
  );
}
