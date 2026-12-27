import { useCallback, useState } from 'react';
import { useNavigate, useSearchParams } from 'react-router';
import { getEvolution, getSummary, listAccounts, listCategories, listMonths } from '../api/client';
import { ButtonLink } from '../components/Button';
import { CategoryOptions } from '../components/CategoryOptions';
import { Failure } from '../components/Failure';
import { SelectField } from '../components/Field';
import { Page } from '../components/Page';
import { EmptyState, Panel } from '../components/Panel';
import { useFocusMain } from '../components/Shell';
import { Table } from '../components/Table';
import { fillText, formatMonth } from '../format';
import { messages } from '../messages';
import { Announced } from './Announced';
import { useAnswer } from './answer';
import { evolutionOf } from './evolution/address';
import { EvolutionPanels, rangeText, uncategorizedOf } from './evolution/EvolutionPanels';
import { lengthOf, monthsToChoose, MOST_MONTHS, rangeWithin, withEnd, type Range } from './evolution/range';
import { AccountFilter } from './transactions/AccountFilter';
import { importInto, limitsOf } from './transactions/address';

const copy = messages.evolution;

/** The months side by side, of everything or of one account, and one category followed along them. */
export function EvolutionScreen() {
  const focusMain = useFocusMain();
  const navigate = useNavigate();
  const [address] = useSearchParams();
  const { accountId, categoryId, from: typedFrom, to: typedTo } = limitsOf(address);

  const answer = useAnswer(
    useCallback(async () => {
      const [accounts, all, { months }] = await Promise.all([
        listAccounts(),
        listCategories(),
        listMonths({ account_id: accountId }),
      ]);
      const categories = all.filter(({ kind }) => kind === 'spending' || kind === 'income');
      // One that is gone, or that cannot be followed, is as if none was chosen.
      const category = categories.find(({ id }) => id === categoryId);
      const { from, to } = rangeWithin(months, { from: typedFrom, to: typedTo });
      const evolution = await getEvolution({ from, to, account_id: accountId, category_id: category?.id });
      const { points } = evolution;
      // A category is lower than it was while some of its movements have none.
      const uncategorized =
        category && points.length > 0
          ? uncategorizedOf(
              await getSummary({ from: points[0]!.month, to: points.at(-1)!.month, account_id: accountId }),
              category.kind === 'income' ? 'income' : 'spending',
            )
          : undefined;
      return { accounts, categories, category, uncategorized, months, evolution, accountId, from, to };
    }, [typedFrom, typedTo, accountId, categoryId]),
  );
  const { value: shown, asking, failed } = answer;
  /** Chosen here, and too long to be shown: the figures stay. Forgotten at another address. */
  const [tooLong, setTooLong] = useState<{ range: Range; at: string }>();
  const at = address.toString();
  const refused = tooLong?.at === at ? tooLong.range : undefined;

  if (shown && shown.months.length === 0 && shown.accountId === undefined && accountId === undefined && !failed) {
    return (
      <Page heading={copy.title}>
        <Panel>
          <EmptyState
            action={
              <ButtonLink to="/importar" icon="upload">
                {messages.transactions.import}
              </ButtonLink>
            }
          >
            {messages.transactions.empty}
          </EmptyState>
        </Panel>
      </Page>
    );
  }

  const points = shown?.evolution.points ?? [];
  // While the answer is on its way, what she chose is what is chosen.
  const range: Range | undefined =
    points.length > 0
      ? {
          from: (asking && typedFrom) || points[0]!.month,
          to: (asking && typedTo) || points.at(-1)!.month,
        }
      : undefined;
  const chosen = refused ?? range;
  const show = (change: Parameters<typeof evolutionOf>[0]) => {
    setTooLong(undefined);
    void navigate(evolutionOf({ from: shown?.from, to: shown?.to, accountId, categoryId: shown?.category?.id, ...change }));
  };
  const chooseEnd = (end: keyof Range, month: string) => {
    const wanted = withEnd(chosen!, end, month);
    if (lengthOf(wanted) > MOST_MONTHS) {
      setTooLong({ range: wanted, at });
    } else {
      show(wanted);
    }
  };
  const monthField = (end: keyof Range, label: string, error?: string) => (
    <SelectField
      label={label}
      error={error}
      value={chosen?.[end] ?? ''}
      onChange={({ target }) => chooseEnd(end, target.value)}
    >
      {monthsToChoose(shown?.months ?? []).map((month) => (
        <option key={month} value={month}>
          {formatMonth(month)}
        </option>
      ))}
    </SelectField>
  );
  const said =
    shown &&
    (points.length === 0
      ? messages.transactions.list.noneInAccount
      : [
          fillText(copy.shown, { range: rangeText(points) }),
          shown.accounts.find(({ id }) => id === shown.accountId)?.name,
          shown.category?.name,
        ]
          .filter(Boolean)
          .join(', '));
  return (
    <Page heading={copy.title}>
      {shown && (
        <div className="period period--range">
          {chosen && (
            <>
              {monthField('from', copy.from, refused && copy.tooLong)}
              {monthField('to', copy.to)}
            </>
          )}
          <AccountFilter
            accounts={shown.accounts}
            accountId={accountId}
            onChoose={(account) => show({ accountId: account, from: undefined, to: undefined })}
          />
          <SelectField
            label={copy.category}
            value={shown.categories.some(({ id }) => id === categoryId) ? categoryId : ''}
            onChange={({ target }) => show({ categoryId: target.value || undefined })}
          >
            <option value="">{copy.noCategory}</option>
            <CategoryOptions categories={shown.categories} />
          </SelectField>
        </div>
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
      {!shown && asking && (
        <Panel heading={copy.months}>
          <Table
            caption={copy.months}
            captionHidden
            loading
            rows={[]}
            rowKey={String}
            columns={[copy.month, copy.income, copy.spending, copy.balance].map((header, index) => ({
              key: header,
              header,
              align: index === 0 ? undefined : 'end',
              cell: () => null,
            }))}
          />
        </Panel>
      )}
      {/* What was asked and did not come is not what is there. */}
      {shown && !failed && (
        <div className={asking ? 'report report--refreshing' : 'report'} aria-busy={asking || undefined}>
          {points.length === 0 ? (
            <Panel>
              <EmptyState
                action={
                  <ButtonLink to={importInto(shown.accountId)} icon="upload">
                    {messages.transactions.import}
                  </ButtonLink>
                }
              >
                {messages.transactions.list.noneInAccount}
              </EmptyState>
            </Panel>
          ) : (
            <EvolutionPanels
              evolution={shown.evolution}
              category={shown.category}
              uncategorized={shown.uncategorized}
              accountId={shown.accountId}
              withData={shown.months}
              cardsFrom={shown.accounts
                .filter(({ id, type }) => type === 'credit_card' && (shown.accountId ?? id) === id)
                .map(({ first_movement_date }) => first_movement_date)}
            />
          )}
        </div>
      )}
    </Page>
  );
}
