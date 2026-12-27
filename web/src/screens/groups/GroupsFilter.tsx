import type { Account } from '../../api/client';
import { ChoiceField, SelectField } from '../../components/Field';
import { formatMonth } from '../../format';
import { messages } from '../../messages';
import { monthsToChoose as monthsOfRange, withEnd } from '../evolution/range';
import { monthsToChoose } from '../report/months';
import { AccountFilter } from '../transactions/AccountFilter';
import type { GroupsOf } from './address';
import { endsOf, monthsFor, PERIODS, periodOf, type Period } from './period';

const copy = messages.groups.filter;
const DIRECTIONS = ['out', 'in'] as const;

/** Of which months, of which account, and what went out or what came in. */
export function GroupsFilter({
  of,
  asRange,
  months,
  accounts,
  onChange,
}: {
  of: GroupsOf;
  /** She asked for a range, whatever its ends. */
  asRange: boolean;
  /** Those with data, the newest first. */
  months: readonly string[];
  accounts: readonly Account[];
  onChange: (change: Partial<GroupsOf>, asRange?: boolean) => void;
}) {
  const period = periodOf(of, asRange);
  const ends = endsOf(of, months);
  const field = (label: string, value: string, options: readonly string[], onChoose: (month: string) => void) => (
    <SelectField label={label} value={value} onChange={({ target }) => onChoose(target.value)}>
      {options.map((month) => (
        <option key={month} value={month}>
          {formatMonth(month)}
        </option>
      ))}
    </SelectField>
  );
  return (
    <div className="period groups-filter">
      <ChoiceField<Period>
        label={copy.period}
        options={PERIODS.map((value) => ({ value, label: copy.periods[value] }))}
        value={period}
        onChoose={(chosen) => onChange(monthsFor(chosen, of, months), chosen === 'range')}
      />
      {period === 'month' &&
        field(copy.month, of.from!, monthsToChoose(months, of.from), (month) => onChange({ from: month, to: month }))}
      {period === 'range' && ends && (
        <>
          {field(copy.from, ends.from, monthsOfRange(months, ends), (month) =>
            onChange(withEnd(ends, 'from', month), true),
          )}
          {field(copy.to, ends.to, monthsOfRange(months, ends), (month) =>
            onChange(withEnd(ends, 'to', month), true),
          )}
        </>
      )}
      <AccountFilter
        accounts={accounts}
        accountId={of.accountId}
        onChoose={(accountId) => onChange({ accountId })}
      />
      <ChoiceField
        label={copy.direction}
        options={DIRECTIONS.map((value) => ({ value, label: copy.directions[value] }))}
        value={of.direction}
        onChoose={(direction) => onChange({ direction })}
      />
    </div>
  );
}
