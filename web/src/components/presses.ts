/** What takes the focus when it is pressed; text fields and lists always do. */
const PRESSED = 'button, input[type="checkbox"], input[type="radio"], input[type="file"]';

const controlOf = (target: Element): Element =>
  target.closest('label')?.control ?? target.closest('a, button, input') ?? target;
const nameOf = (control: Element) => control.getAttribute('aria-label') ?? control.textContent;

/**
 * Two things that browsers do differently, or not at all, for whoever uses the
 * mouse. Returns the function that stops watching.
 *
 * - Safari does not focus a button or a box that is clicked. The focus is where
 *   she goes on from: after a question it goes back to what opened it.
 * - The second click of a double click goes to whatever is there by then. When
 *   the first one put something else there (a question answered, an import
 *   done), it would press what she never saw: it does nothing. The same button
 *   with another name is something else too.
 */
export function watchPresses(): () => void {
  let first: { control: Element; name: string | null } | undefined;

  function handle(event: MouseEvent) {
    // `detail` counts the clicks made in the same place one right after the
    // other, by the time of her system. It is 0 when the keyboard made it.
    if (event.detail === 0 || !(event.target instanceof Element)) {
      return;
    }
    const control = controlOf(event.target);
    if (event.detail > 1 && first && (control !== first.control || nameOf(control) !== first.name)) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    if (event.type !== 'click') {
      return;
    }
    if (event.detail === 1) {
      first = { control, name: nameOf(control) };
    }
    if (control instanceof HTMLElement && control.matches(PRESSED) && document.activeElement !== control) {
      control.focus({ preventScroll: true });
    }
  }

  // Before anything else hears of it. A list opens already with the button down.
  const heard = ['mousedown', 'click'] as const;
  heard.forEach((name) => window.addEventListener(name, handle, true));
  return () => heard.forEach((name) => window.removeEventListener(name, handle, true));
}
