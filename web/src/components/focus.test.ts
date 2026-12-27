import { afterEach, expect, test, vi } from 'vitest';
import { focusInSight } from './focus';

afterEach(() => {
  document.body.replaceChildren();
  document.documentElement.removeAttribute('style');
});

test.each([
  ['in sight', 300, 344, '', 0],
  ['below the window', 1200, 1244, '', 1],
  ['above it', -60, -16, '', 1],
  ['half of it below', window.innerHeight - 20, window.innerHeight + 24, '', 1],
  ['under the message that follows her', 60, 104, '104px', 1],
])('what takes the focus is shown at once, and does not move when it is already in sight: %s', (_where, top, bottom, padding, times) => {
  document.documentElement.style.scrollPaddingTop = padding;
  const button = document.body.appendChild(document.createElement('button'));
  button.getBoundingClientRect = () => ({ top, bottom }) as DOMRect;
  const show = (button.scrollIntoView = vi.fn());
  const focus = vi.spyOn(button, 'focus');
  focusInSight(button);
  expect(document.activeElement).toBe(button);
  // Not left to the browser: in Safari it comes late, or never.
  expect(focus).toHaveBeenCalledExactlyOnceWith({ preventScroll: true });
  expect(show).toHaveBeenCalledTimes(times);
});

test('nothing to focus is nothing to do', () => {
  expect(() => focusInSight(undefined)).not.toThrow();
});
