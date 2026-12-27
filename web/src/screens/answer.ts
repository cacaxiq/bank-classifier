import { useCallback, useEffect, useRef, useState } from 'react';
import { onImportStored } from '../api/client';

export type Answer<Value> = {
  /** The last answer. It stays while a newer one is on its way, or failed. */
  value: Value | undefined;
  asking: boolean;
  failed: boolean;
  again: () => void;
};

/**
 * What the application answers to `ask`, asked again whenever `ask` changes
 * and when an import ends. An answer to an earlier question is dropped.
 */
export function useAnswer<Value>(ask: () => Promise<Value>): Answer<Value> {
  const [value, setValue] = useState<Value>();
  const [state, setState] = useState<'asking' | 'answered' | 'failed'>('asking');
  const question = useRef(0);

  const again = useCallback(() => {
    const current = ++question.current;
    setState('asking');
    ask().then(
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
  }, [ask]);

  useEffect(() => {
    again();
    const stopListening = onImportStored(again);
    return () => {
      question.current += 1;
      stopListening();
    };
  }, [again]);

  return { value, asking: state === 'asking', failed: state === 'failed', again };
}
