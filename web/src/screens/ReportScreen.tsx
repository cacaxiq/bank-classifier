import { useCallback, useEffect } from 'react';
import { useLocation, useNavigate, useSearchParams } from 'react-router';
import { getSummary, listAccounts, listMonths } from '../api/client';
import { Button, ButtonLink } from '../components/Button';
import { Failure } from '../components/Failure';
import { SelectField } from '../components/Field';
import { Page } from '../components/Page';
import { EmptyState, Panel } from '../components/Panel';
import { useFocusMain } from '../components/Shell';
import { fillText, formatMonth } from '../format';
import { messages } from '../messages';
import { Announced } from './Announced';
import { useAnswer } from './answer';
import { MonthReport } from './report/MonthReport';
import { chooseMonth, monthOf, monthsBeside, monthsToChoose } from './report/months';
import { AccountFilter } from './transactions/AccountFilter';
import { ACCOUNT_PARAMETER, importInto, reportOf } from './transactions/address';

const copy = messages.report;

/** Kept with the visit: another account was chosen, so an empty month gives way to its most recent. */
type Visit = { orLatest?: boolean } | null;

/** One month: what came in, what went out, and where it went. */
export function ReportScreen() {
  const focusMain = useFocusMain();
  const navigate = useNavigate();
  const [address] = useSearchParams();
  const orLatest = (useLocation().state as Visit)?.orLatest === true;
  const asked = monthOf(address);
  const accountId = address.get(ACCOUNT_PARAMETER) || undefined;

  const answer = useAnswer(
    useCallback(async () => {
      const [accounts, { months }] = await Promise.all([listAccounts(), listMonths({ account_id: accountId })]);
      const month = chooseMonth(months, asked, orLatest);
      const summary =
        month !== undefined && months.includes(month)
          ? await getSummary({ from: month, to: month, account_id: accountId })
          : undefined;
      return { accounts, months, month, accountId, summary };
    }, [asked, accountId, orLatest]),
  );
  const { value: shown, asking, failed } = answer;

  // The address says what is shown, so that coming back shows the same.
  const settled = !asking && !failed && shown && shown.accountId === accountId ? shown.month : undefined;
  useEffect(() => {
    if (orLatest && settled !== undefined && settled !== asked) {
      void navigate(reportOf({ month: settled, accountId }), { replace: true });
    }
  }, [orLatest, settled, asked, accountId, navigate]);

  const saidOf = (one: NonNullable<typeof shown>) => {
    if (one.month === undefined) {
      return messages.transactions.list.noneInAccount;
    }
    const month = formatMonth(one.month);
    const account = one.accounts.find(({ id }) => id === one.accountId)?.name;
    if (!one.summary) {
      return fillText(copy.nothingInMonth, { month });
    }
    return account === undefined ? fillText(copy.of, { month }) : fillText(copy.ofAccount, { month, account });
  };
  const importFile = (
    <ButtonLink to={importInto(accountId)} icon="upload">
      {messages.transactions.import}
    </ButtonLink>
  );
  if (shown && shown.accountId === undefined && accountId === undefined && shown.months.length === 0 && !failed) {
    return (
      <Page heading={copy.title}>
        <Panel>
          <EmptyState action={importFile}>{messages.transactions.empty}</EmptyState>
        </Panel>
      </Page>
    );
  }

  // Before the answer, the buttons go on from the month asked for.
  const month = asked !== undefined && !orLatest ? asked : shown?.month;
  const { previous, next } = monthsBeside(shown?.months ?? [], month);
  const go = (to: string | undefined) => to !== undefined && void navigate(reportOf({ month: to, accountId }));
  /** What was asked did not come: what is there is of something else. */
  const stale = failed && shown !== undefined;
  return (
    <Page heading={copy.title}>
      {shown && (
        <div className="period">
          {shown.months.length > 0 && (
            <>
              <div className="period__month">
                <SelectField label={copy.month} value={month ?? ''} onChange={({ target }) => go(target.value)}>
                  {monthsToChoose(shown.months, month).map((one) => (
                    <option key={one} value={one}>
                      {formatMonth(one)}
                    </option>
                  ))}
                </SelectField>
              </div>
              {/* At the ends they keep the focus and do nothing. */}
              <div className="period__turn">
                <Button waiting={previous === undefined} onClick={() => go(previous)}>
                  {copy.previous}
                </Button>
                <Button waiting={next === undefined} onClick={() => go(next)}>
                  {copy.next}
                </Button>
              </div>
            </>
          )}
          <AccountFilter
            accounts={shown.accounts}
            accountId={accountId}
            onChoose={(chosen) =>
              void navigate(reportOf({ month, accountId: chosen }), { state: { orLatest: true } satisfies Visit })
            }
          />
        </div>
      )}
      <Announced text={shown && saidOf(shown)} />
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
        <div
          className={shown && asking ? 'report report--refreshing' : 'report'}
          aria-busy={(shown && asking) || undefined}
        >
          {shown && !shown.summary ? (
            <Panel>
              {shown.month === undefined ? (
                <EmptyState action={importFile}>{messages.transactions.list.noneInAccount}</EmptyState>
              ) : (
                <EmptyState>{fillText(copy.nothingInMonth, { month: formatMonth(shown.month) })}</EmptyState>
              )}
            </Panel>
          ) : (
            <MonthReport
              summary={shown?.summary}
              month={shown?.month}
              accountId={shown?.accountId}
              accounts={shown?.accounts ?? []}
            />
          )}
        </div>
      )}
    </Page>
  );
}
