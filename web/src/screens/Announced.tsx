import { useState } from 'react';

/**
 * Says what a screen shows now, each time it changes. What it opened with is
 * not a change: the heading says it.
 */
export function Announced({ text }: { text: string | undefined }) {
  const [opened, setOpened] = useState(text);
  const [changed, setChanged] = useState(false);
  if (opened === undefined && text !== undefined) {
    setOpened(text);
  }
  if (!changed && opened !== undefined && text !== opened) {
    setChanged(true);
  }
  return (
    <p className="visually-hidden" role="status">
      {changed && text}
    </p>
  );
}
