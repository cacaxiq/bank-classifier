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
        target.focus();
      }
    }
  }
  heading.addEventListener('keydown', goOn);
  heading.addEventListener('blur', () => heading.removeEventListener('keydown', goOn), { once: true });
}

/** What had the focus is no longer there. */
export const focusIsLost = () => document.activeElement === null || document.activeElement === document.body;
