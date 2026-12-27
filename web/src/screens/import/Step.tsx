import { useEffect, useRef, type ReactNode } from 'react';
import { Panel } from '../../components/Panel';

/** A step that has just appeared: reading and the keyboard go on from it. */
export function Step({ heading, children }: { heading: string; children: ReactNode }) {
  const title = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    title.current?.focus({ preventScroll: true });
    // The step as a whole, not only its heading at the edge of the window.
    title.current?.closest('section')?.scrollIntoView?.({ block: 'start' });
  }, []);
  return (
    <Panel heading={heading} headingRef={title}>
      <div className="step">{children}</div>
    </Panel>
  );
}
