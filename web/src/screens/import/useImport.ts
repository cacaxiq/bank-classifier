import { useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import {
  ApiFailure,
  importStatement,
  tellImportFailed,
  type ColumnMapping,
  type Confirmed,
  type FoundInOtherAccount,
  type ImportResult,
  type ProblemCode,
  type Statement,
} from '../../api/client';
import { importProblem } from './problems';
import { focusInSight } from '../../components/focus';

/** The refusals that ask for a confirmation. */
const MISSING: Partial<Record<ProblemCode, keyof Confirmed>> = {
  money_in_unconfirmed: 'moneyIn',
  found_in_other_account: 'otherAccount',
};

/**
 * Sends the import and tells how it ended, beside the step or, when she has
 * left it, wherever she is. Also keeps what she confirmed of its warnings.
 */
export function useImport({
  statement,
  found,
  importConfirmed,
  onImporting,
  onImported,
  onUnconfirmed,
}: {
  statement: Statement;
  /** What the last reading found in another account. */
  found: FoundInOtherAccount | undefined;
  /** The import she has already confirmed for this file, in the step before. */
  importConfirmed?: string;
  onImporting: (importing: boolean) => void;
  onImported: (result: ImportResult) => void;
  /** The application says that this is still to confirm: shows its warning. */
  onUnconfirmed: (what: keyof Confirmed) => void | Promise<void>;
}) {
  const [importing, setImporting] = useState(false);
  const [refused, setRefused] = useState<string>();
  const [moneyIn, setMoneyIn] = useState(false);
  /** The import whose movements she said are others: with another one, it is another question. */
  const [otherImport, setOtherImport] = useState(importConfirmed);
  const confirmed: Confirmed = { moneyIn, otherAccount: found !== undefined && found.import_id === otherImport };
  const confirm = (what: keyof Confirmed, yes: boolean) =>
    what === 'moneyIn' ? setMoneyIn(yes) : setOtherImport(yes ? found?.import_id : undefined);
  /** The box of each warning: it takes the focus when it is what is missing. */
  const moneyInBox = useRef<HTMLInputElement>(null);
  const otherAccountBox = useRef<HTMLInputElement>(null);
  const isHere = useRef(true);
  useEffect(() => {
    isHere.current = true;
    return () => {
      isHere.current = false;
    };
  }, []);

  async function submit(mapping: ColumnMapping) {
    const busy = (value: boolean) => {
      setImporting(value);
      onImporting(value);
    };
    setRefused(undefined);
    busy(true);
    try {
      onImported(await importStatement(statement, mapping, confirmed));
    } catch (failure) {
      if (!isHere.current) {
        tellImportFailed(statement.file.name);
        return;
      }
      const missing = failure instanceof ApiFailure ? MISSING[failure.code] : undefined;
      if (missing) {
        try {
          await onUnconfirmed(missing);
        } catch (second) {
          setRefused(importProblem(second));
        }
        // The button pressed is disabled now: the focus goes to what is missing.
        flushSync(() => {
          confirm(missing, false);
          busy(false);
        });
        focusInSight((missing === 'moneyIn' ? moneyInBox : otherAccountBox).current);
        return;
      }
      setRefused(importProblem(failure));
    }
    busy(false);
  }

  /** Another reading is another thing to confirm; an import found in another account can be the same. */
  function forget() {
    setRefused(undefined);
    setMoneyIn(false);
  }
  const answerTo = (what: keyof Confirmed, disabled: boolean) => ({
    ref: what === 'moneyIn' ? moneyInBox : otherAccountBox,
    confirmed: confirmed[what] ?? false,
    disabled: importing || disabled,
    onConfirm: (yes: boolean) => confirm(what, yes),
  });
  return { importing, refused, confirmed, answerTo, forget, submit };
}
