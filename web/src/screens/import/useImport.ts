import { useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import {
  ApiFailure,
  importStatement,
  tellImportFailed,
  type ColumnMapping,
  type Confirmed,
  type ImportResult,
  type ProblemCode,
  type Statement,
} from '../../api/client';
import { importProblem } from './problems';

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
  onImporting,
  onImported,
  onUnconfirmed,
}: {
  statement: Statement;
  onImporting: (importing: boolean) => void;
  onImported: (result: ImportResult) => void;
  /** The application says that this is still to confirm: shows its warning. */
  onUnconfirmed: (what: keyof Confirmed) => void | Promise<void>;
}) {
  const [importing, setImporting] = useState(false);
  const [refused, setRefused] = useState<string>();
  const [confirmed, setConfirmed] = useState<Confirmed>({});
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
          setConfirmed((last) => ({ ...last, [missing]: false }));
          busy(false);
        });
        (missing === 'moneyIn' ? moneyInBox : otherAccountBox).current?.focus();
        return;
      }
      setRefused(importProblem(failure));
    }
    busy(false);
  }

  /** Another reading is another thing to confirm; the account is still the same. */
  function forget() {
    setRefused(undefined);
    setConfirmed(({ otherAccount }) => ({ otherAccount }));
  }
  const answerTo = (what: keyof Confirmed, disabled: boolean) => ({
    ref: what === 'moneyIn' ? moneyInBox : otherAccountBox,
    confirmed: confirmed[what] ?? false,
    disabled: importing || disabled,
    onConfirm: (yes: boolean) => setConfirmed((last) => ({ ...last, [what]: yes })),
  });
  return { importing, refused, confirmed, answerTo, forget, submit };
}
