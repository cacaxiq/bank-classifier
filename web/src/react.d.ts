// The part of React this interface uses.
//
// React ships no types and `@types/react` is not on the approved dependency
// list (architecture section 9.1). Once it is approved, delete this file and
// add the package: nothing else changes.

declare module 'react' {
  export type ReactNode =
    | JSX.Element
    | string
    | number
    | boolean
    | null
    | undefined
    | Iterable<ReactNode>;

  export type EffectCleanup = () => void;

  export function useState<State>(
    initial: State | (() => State),
  ): [State, (next: State | ((previous: State) => State)) => void];
  export function useEffect(
    effect: () => void | EffectCleanup,
    dependencies?: readonly unknown[],
  ): void;
  export function StrictMode(props: { children?: ReactNode }): JSX.Element;

  export namespace JSX {
    interface Element {
      readonly type: unknown;
      readonly props: unknown;
      readonly key: string | null;
    }

    type ElementType = keyof IntrinsicElements | ((props: never) => ReactNode);

    interface ElementChildrenAttribute {
      children: unknown;
    }

    interface IntrinsicAttributes {
      key?: string | number;
    }

    interface HtmlAttributes {
      children?: ReactNode;
      className?: string;
      id?: string;
      'aria-busy'?: boolean;
    }

    interface IntrinsicElements {
      h1: HtmlAttributes;
      main: HtmlAttributes;
      p: HtmlAttributes;
      title: HtmlAttributes;
    }
  }
}

declare module 'react/jsx-runtime' {
  export type { JSX } from 'react';
  export const jsx: unknown;
  export const jsxs: unknown;
  export const Fragment: (props: { children?: import('react').ReactNode }) => import('react').JSX.Element;
}

declare module 'react-dom/client' {
  export function createRoot(container: Element): {
    render(children: import('react').ReactNode): void;
    unmount(): void;
  };
}
