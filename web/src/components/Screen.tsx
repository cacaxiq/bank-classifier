import type { ReactNode } from 'react';
import { Brand } from './Brand';
import { Welcome } from './Page';

/** The frame of the screens shown before there is a session: no shell. */
export function Screen({ heading, children }: { heading: string; children?: ReactNode }) {
  return (
    <div className="shell">
      <div className="shell__bar">
        <span className="brand">
          <Brand />
        </span>
      </div>
      <main className="shell__main">
        <Welcome heading={heading}>{children}</Welcome>
      </main>
    </div>
  );
}
