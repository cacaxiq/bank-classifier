import { useCallback, useEffect, useRef } from 'react';
import { listCategories, type Category } from '../../api/client';
import { useAnswer } from '../answer';

/** What the screen is told when a question reads the categories again. */
export type CurrentTold = {
  onRead: (categories: Category[]) => void;
  /** It was deleted in the meantime, in another window. */
  onGone: () => void;
};

/**
 * The category as it is when a question about it opens: an import or another
 * window can have changed its numbers since the list was read. `read` brings
 * whatever else the question needs, at the same time.
 */
export function useCurrent<More>(id: string, read: (id: string) => Promise<More>, told: CurrentTold) {
  const answer = useAnswer(
    useCallback(async () => {
      const [categories, more] = await Promise.all([listCategories(), read(id)]);
      return { categories, more };
    }, [id, read]),
  );
  const tell = useRef(told);
  useEffect(() => {
    tell.current = told;
  });
  const { value } = answer;
  useEffect(() => {
    if (value) {
      tell.current.onRead(value.categories);
      if (!value.categories.some((category) => category.id === id)) {
        tell.current.onGone();
      }
    }
  }, [value, id]);
  return {
    now: value?.categories.find((category) => category.id === id),
    categories: value?.categories,
    more: value?.more,
    /** There are no numbers, and none is on its way. */
    failed: answer.failed && !value,
    again: answer.again,
  };
}
