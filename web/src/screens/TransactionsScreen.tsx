import { useCallback, useRef, useState } from 'react';
import { getSummary, listCategories, listTransactions, type TransactionPage } from '../api/client';
import { ButtonLink } from '../components/Button';
import { Failure } from '../components/Failure';
import { Page } from '../components/Page';
import { EmptyState, Panel } from '../components/Panel';
import { useFocusMain } from '../components/Shell';
import { messages } from '../messages';
import { useAnswer } from './answer';
import { SummaryPanel, type Period } from './transactions/SummaryPanel';
import { TransactionsPanel } from './transactions/TransactionsPanel';

const copy = messages.transactions;

const PAGE_SIZE = 50;

async function readSummary() {
  const [summary, categories] = await Promise.all([getSummary(), listCategories()]);
  return { summary, uncategorizedId: categories.find(({ kind }) => kind === 'uncategorized')?.id };
}

type ReadPage = TransactionPage & { offset: number; period: Period | undefined };

const readPage = async (offset: number): Promise<Omit<ReadPage, 'period'>> => ({
  ...(await listTransactions({ limit: PAGE_SIZE, offset })),
  offset,
});

/**
 * The dates of the oldest and of the newest movement. The list is newest
 * first, so they are its two ends: only an end outside this page is asked for.
 */
async function readPeriod({ items, offset, total_count }: Omit<ReadPage, 'period'>): Promise<Period | undefined> {
  const dateAt = async (position: number) =>
    (items[position - offset] ?? (await listTransactions({ limit: 1, offset: position })).items[0])?.movement_date;
  if (total_count === 0) {
    return undefined;
  }
  const [to, from] = await Promise.all([dateAt(0), dateAt(total_count - 1)]);
  return from && to ? { from, to } : undefined;
}

/** Where the money went: the totals of everything imported, then each movement. */
export function TransactionsScreen() {
  const focusMain = useFocusMain();
  const [offset, setOffset] = useState(0);
  const summary = useAnswer(readSummary);
  // The period is the same on every page: it is read again only when the
  // number of movements changes, because an import only adds.
  const known = useRef<Pick<ReadPage, 'total_count' | 'period'>>(undefined);
  const page = useAnswer(
    useCallback(async (): Promise<ReadPage> => {
      const answer = await readPage(offset);
      if (known.current?.total_count !== answer.total_count) {
        known.current = { total_count: answer.total_count, period: await readPeriod(answer) };
      }
      return { ...answer, period: known.current.period };
    }, [offset]),
  );

  const importFile = (
    <ButtonLink to="/importar" icon="upload">
      {copy.import}
    </ButtonLink>
  );
  if (page.value?.total_count === 0) {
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
      {(summary.failed || (page.failed && !page.value)) && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            [summary, page].filter(({ failed }) => failed).forEach(({ again }) => again());
          }}
        />
      )}
      {(summary.value || summary.asking) && (
        <SummaryPanel
          summary={summary.value?.summary}
          period={page.value?.period}
          uncategorizedId={summary.value?.uncategorizedId}
        />
      )}
      {(page.value || page.asking) && (
        <TransactionsPanel
          page={page.value}
          limit={PAGE_SIZE}
          asking={page.asking}
          failed={page.failed}
          onRetry={page.again}
          // The page asked for before, when that failed, is asked for again.
          onOffset={(next) => (next === offset ? page.again() : setOffset(next))}
        />
      )}
    </Page>
  );
}
