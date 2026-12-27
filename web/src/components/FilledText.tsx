import { Fragment, type ReactNode } from 'react';

/**
 * A text of the catalogue with elements in the places it marks: `{category}`.
 * For what came from a file or from the person, which goes inside `<bdi>`.
 */
export function FilledText({
  text,
  values,
}: {
  text: string;
  values: Readonly<Record<string, ReactNode>>;
}) {
  // The odd pieces are the names of the places.
  return text.split(/\{(\w+)\}/).map((piece, index) => (
    <Fragment key={index}>{index % 2 === 1 ? values[piece] : piece}</Fragment>
  ));
}
