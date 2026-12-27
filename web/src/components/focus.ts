/**
 * Moves the focus to something that may be out of sight, and shows it. Safari
 * scrolls to what takes the focus only some time later, and not at all when the
 * page changes meanwhile, as it does after a dialog closes: so it is not left to
 * the browser. What is already in sight does not move.
 */
export function focusInSight(element: HTMLElement | null | undefined) {
  if (!element) {
    return;
  }
  element.focus({ preventScroll: true });
  const { top, bottom } = element.getBoundingClientRect();
  // Under a message that follows her down the page, or under the bar of actions
  // at the bottom, it is not in sight either. The style sheet says how much they take.
  const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(document.documentElement);
  const [above, below] = [scrollPaddingTop, scrollPaddingBottom].map((size) => parseFloat(size) || 0) as [number, number];
  if (top < above || bottom > window.innerHeight - below) {
    element.scrollIntoView?.({ block: 'center' });
  }
}

/**
 * After something of a list has gone: the focus rests on the heading of the
 * list, the window does not move, and the first Tab goes on to `next`, which
 * is looked for only then. Leaving the heading forgets it.
 */
export function restOnHeading(heading: HTMLElement | null, next: () => HTMLElement | null | undefined) {
  if (!heading) {
    return;
  }
  heading.focus({ preventScroll: true });
  function goOn(event: KeyboardEvent) {
    if (event.key === 'Tab' && !event.shiftKey) {
      const target = next();
      if (target) {
        event.preventDefault();
        focusInSight(target);
      }
    }
  }
  heading.addEventListener('keydown', goOn);
  heading.addEventListener('blur', () => heading.removeEventListener('keydown', goOn), { once: true });
}

/** What had the focus is no longer there. */
export const focusIsLost = () => document.activeElement === null || document.activeElement === document.body;
