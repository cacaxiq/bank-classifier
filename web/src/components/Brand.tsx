import { messages } from '../messages';

/** The product's mark, one tile in four, and its name. */
export function Brand() {
  return (
    <>
      <svg className="brand__mark" viewBox="0 0 80 80" aria-hidden="true" focusable="false">
        <rect className="azulejo__night" width="80" height="80" />
        <path className="azulejo__wash" d="M40 40H0A40 40 0 0 1 40 0Z" />
        <path className="azulejo__cobalt" d="M40 0H80V40Z" />
        <path className="azulejo__cobalt" d="M0 40H40V80Z" />
        <path className="azulejo__sun" d="M40 40H80A40 40 0 0 1 40 80Z" />
      </svg>
      <span className="brand__name">{messages.product.name}</span>
    </>
  );
}
