import { useCallback, useEffect, useRef, useState } from 'react';
import { onImportStored } from '../api/client';

export type Answer<Value> = {
  /** The last answer. It stays while a newer one is on its way, or failed. */
  value: Value | undefined;
  asking: boolean;
  failed: boolean;
  again: () => void;
  /** Changes the last answer in place, with what is already known. */
  update: (change: (value: Value) => Value) => void;
};

/**
 * What the application answers to `ask`, asked again whenever `ask` changes
 * and when an import ends. An answer to an earlier question is dropped.
 */
export function useAnswer<Value>(ask: () => Promise<Value>): Answer<Value> {
  const [value, setValue] = useState<Value>();
  const [state, setState] = useState<'asking' | 'answered' | 'failed'>('asking');
  const question = useRef(0);
  const latest = useRef(ask);

  const again = useCallback(() => {
    const current = ++question.current;
    setState('asking');
    latest.current().then(
      (answer) => {
        if (current === question.current) {
          setValue(answer);
          setState('answered');
        }
      },
      () => {
        if (current === question.current) {
          setState('failed');
        }
      },
    );
  }, []);
  const update = useCallback(
    (change: (value: Value) => Value) => setValue((last) => (last === undefined ? last : change(last))),
    [],
  );

  useEffect(() => {
    latest.current = ask;
    again();
    const stopListening = onImportStored(again);
    return () => {
      question.current += 1;
      stopListening();
    };
  }, [ask, again]);

  return { value, asking: state === 'asking', failed: state === 'failed', again, update };
}
