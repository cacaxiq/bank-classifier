import type { ReactNode, Ref } from 'react';
import { messages } from '../messages';
import { Azulejo } from './Azulejo';

/** One screen inside the shell: its only first-level heading and its content. */
export function Page({
  heading,
  headingRef,
  title,
  lede,
  actions,
  children,
}: {
  heading: string;
  /** Given when the heading takes the focus. */
  headingRef?: Ref<HTMLHeadingElement>;
  /** For the tab, when the heading comes from a file: the browser keeps the titles of the pages visited. */
  title?: string;
  lede?: ReactNode;
  /** The main action of the screen, when it is not inside the content. */
  actions?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className="page">
      <title>{`${title ?? heading} · ${messages.product.name}`}</title>
      <div className="page__head">
        <div className="page__title">
          <h1 ref={headingRef} tabIndex={headingRef ? -1 : undefined}>
            {title === undefined ? heading : <bdi>{heading}</bdi>}
          </h1>
          {lede && <p className="page__lede">{lede}</p>}
        </div>
        {actions}
      </div>
      {children}
    </div>
  );
}

/** The screens with nothing behind them yet: a text beside a wall of tiles. */
export function Welcome({
  heading,
  headingRef,
  children,
}: {
  heading: string;
  /** Given when the heading takes the focus. */
  headingRef?: Ref<HTMLHeadingElement>;
  children: ReactNode;
}) {
  return (
    <div className="welcome page">
      <title>{messages.product.name}</title>
      <div className="welcome__content">
        <h1 ref={headingRef} tabIndex={headingRef ? -1 : undefined}>
          {heading}
        </h1>
        {children}
      </div>
      <div className="welcome__tiles">
        <Azulejo columns={6} rows={7} />
        {/* In place of the wall while the tiles are a strip: see `.azulejo--strip`. */}
        <Azulejo columns={14} rows={2} strip />
      </div>
    </div>
  );
}
