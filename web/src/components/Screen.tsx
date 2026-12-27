import { useEffect, useRef, type ReactNode } from 'react';
import { Brand } from './Brand';
import { Welcome } from './Page';

/**
 * The frame of the screens shown while there is no session: no shell. It can
 * take the place of a screen in use, so the focus goes to its heading.
 */
export function Screen({ heading, children }: { heading: string; children?: ReactNode }) {
  const title = useRef<HTMLHeadingElement>(null);
  useEffect(() => title.current?.focus(), []);
  return (
    <div className="shell">
      <header className="shell__bar">
        <span className="brand">
          <Brand />
        </span>
      </header>
      <main className="shell__main">
        <Welcome heading={heading} headingRef={title}>{children}</Welcome>
      </main>
    </div>
  );
}
