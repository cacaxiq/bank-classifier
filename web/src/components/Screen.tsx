import type { ReactNode } from 'react';
import { messages } from '../messages';

/** The frame of every screen: one main region with the screen's heading. */
export function Screen({ heading, children }: { heading: string; children?: ReactNode }) {
  return (
    <main className="screen">
      <title>{messages.product.name}</title>
      <h1>{heading}</h1>
      {children}
    </main>
  );
}
