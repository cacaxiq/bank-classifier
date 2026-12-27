import { messages } from '../messages';

/**
 * In place of a screen whose kind is not known yet. It appears only when the
 * answer takes long enough to be noticed, so a quick one does not flicker.
 */
export function Loading() {
  return (
    <p className="loading" role="status">
      <span className="spinner" aria-hidden="true" />
      {messages.loading}
    </p>
  );
}
