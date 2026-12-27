import { useLayoutEffect, useRef } from 'react';

/** How long the page has to stay as it is, with nothing on its way, to be taken as whole. */
const STILL_MS = 1000;
/** What she does herself: from then on the place is hers. */
const HERS = ['wheel', 'touchstart', 'pointerdown', 'keydown'] as const;

const page = () => document.documentElement;
const isOnItsWay = () => document.querySelector('main [aria-busy="true"], main .skeleton, main .loading') !== null;

/**
 * Keeps the page at `goal` while its content arrives: until then there is no
 * such place, and each part that comes moves the others. Ends when she does
 * something, or when the page is whole. Returns the function that ends it.
 */
function holdAt(goal: number, ended: () => void): () => void {
  let still: ReturnType<typeof setTimeout> | undefined;
  const put = () => {
    // As far as it goes for now.
    page().scrollTop = goal;
  };
  const wait = () => {
    clearTimeout(still);
    still = setTimeout(() => (isOnItsWay() ? wait() : end()), STILL_MS);
  };
  const moved = () => {
    if (Math.abs(page().scrollTop - goal) >= 1) {
      put();
    }
  };
  const sized =
    typeof ResizeObserver === 'undefined'
      ? undefined
      : new ResizeObserver(() => {
          put();
          wait();
        });
  function end() {
    clearTimeout(still);
    sized?.disconnect();
    window.removeEventListener('scroll', moved);
    HERS.forEach((name) => window.removeEventListener(name, end, true));
    ended();
  }
  put();
  wait();
  sized?.observe(document.body);
  // A list that arrives goes to its heading, and the browser has an idea of its own.
  window.addEventListener('scroll', moved);
  HERS.forEach((name) => window.addEventListener(name, end, { capture: true, passive: true }));
  return end;
}

/**
 * Where she was in each visit of the history, kept while the program is open.
 * Going back leads there: the browser tries it too, but once, and before the
 * screen has read its data again. A new screen starts at its beginning.
 */
export function usePlace(visit: string, pathname: string, wentBack: boolean) {
  const places = useRef(new Map<string, number>());
  const now = useRef({ visit, pathname });
  const holding = useRef<() => void>(undefined);

  useLayoutEffect(() => {
    const before = now.current;
    if (before.visit === visit) {
      return;
    }
    now.current = { visit, pathname };
    holding.current?.();
    const place = places.current.get(visit);
    if (wentBack && place !== undefined) {
      holding.current = holdAt(place, () => (holding.current = undefined));
      return;
    }
    if (!wentBack && before.pathname !== pathname) {
      page().scrollTop = 0;
    }
    places.current.set(visit, page().scrollTop);
  }, [visit, pathname, wentBack]);

  useLayoutEffect(() => {
    // While a place is being kept, where the page is meanwhile is not hers.
    const remember = () => {
      if (!holding.current) {
        places.current.set(now.current.visit, page().scrollTop);
      }
    };
    remember();
    window.addEventListener('scroll', remember, { passive: true });
    return () => {
      window.removeEventListener('scroll', remember);
      holding.current?.();
    };
  }, []);
}
