import { messages } from '../messages';

/** In place of a figure that cannot be calculated, such as a part of nothing. */
export function NoValue() {
  return (
    <>
      <span aria-hidden="true">{messages.noValue.mark}</span>
      <span className="visually-hidden">{messages.noValue.said}</span>
    </>
  );
}
