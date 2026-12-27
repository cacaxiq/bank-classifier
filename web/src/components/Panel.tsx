import { useId, type ReactNode, type Ref } from 'react';
import { Azulejo } from './Azulejo';

/** A block of a screen with its own second-level heading. */
export function Panel({
  heading,
  headingRef,
  actions,
  children,
}: {
  heading?: string;
  /** Given when the heading takes the focus. */
  headingRef?: Ref<HTMLHeadingElement>;
  actions?: ReactNode;
  children: ReactNode;
}) {
  const id = useId();
  return (
    <section className="panel" aria-labelledby={heading ? id : undefined}>
      {heading && (
        <div className="panel__head">
          <h2 id={id} ref={headingRef} tabIndex={headingRef ? -1 : undefined}>
            {heading}
          </h2>
          {actions}
        </div>
      )}
      {children}
    </section>
  );
}

/** Nothing here yet: says why, and offers the way to change that. */
export function EmptyState({
  title,
  children,
  action,
}: {
  /** The state in one line, when there is more to say or it is good news. */
  title?: string;
  children?: string;
  action?: ReactNode;
}) {
  return (
    <div className="empty">
      <div className="empty__tiles">
        <Azulejo columns={3} rows={2} />
      </div>
      <div className="empty__text">
        {title && <p className="empty__title">{title}</p>}
        {children && <p>{children}</p>}
      </div>
      {action}
    </div>
  );
}
