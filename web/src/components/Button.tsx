import type { ComponentProps, MouseEvent, ReactNode } from 'react';
import { Link } from 'react-router';
import { Icon, type IconName } from './Icon';

type Variant = 'primary' | 'secondary' | 'quiet' | 'danger';

type ButtonProps = Omit<ComponentProps<'button'>, 'className' | 'aria-busy' | 'aria-disabled'> & {
  children: ReactNode;
  variant?: Variant;
  icon?: IconName;
  /** While true the button keeps the focus and its place, and does nothing. */
  busy?: boolean;
  /** The label while busy, for example "A criar…". */
  busyLabel?: string;
  /** It cannot be pressed yet, and will be in a moment: unlike `disabled`, it can take the focus. */
  waiting?: boolean;
};

export function Button({
  children,
  variant = 'secondary',
  icon,
  busy = false,
  busyLabel,
  waiting = false,
  type = 'button',
  onClick,
  ...rest
}: ButtonProps) {
  function clicked(event: MouseEvent<HTMLButtonElement>) {
    if (busy || waiting) {
      // Also stops a form from being sent twice, by pointer or by Enter.
      event.preventDefault();
      return;
    }
    onClick?.(event);
  }
  return (
    <button
      {...rest}
      type={type}
      className={`button button--${variant}`}
      aria-busy={busy || undefined}
      aria-disabled={busy || waiting || undefined}
      onClick={clicked}
    >
      {busy ? <span className="spinner" aria-hidden="true" /> : icon && <Icon name={icon} />}
      <span>{busy && busyLabel ? busyLabel : children}</span>
    </button>
  );
}

/** A button with an icon only; the label is its accessible name. */
export function IconButton({
  icon,
  label,
  onClick,
}: {
  icon: IconName;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      className="button button--quiet button--icon"
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      <Icon name={icon} />
    </button>
  );
}

/** Goes to another screen, with the weight of a button. */
export function ButtonLink({
  to,
  state,
  children,
  variant = 'primary',
  icon,
}: {
  to: string;
  /** Kept with the visit. */
  state?: unknown;
  children: ReactNode;
  variant?: Exclude<Variant, 'danger'>;
  icon?: IconName;
}) {
  return (
    <Link to={to} state={state} className={`button button--${variant}`}>
      {icon && <Icon name={icon} />}
      <span>{children}</span>
    </Link>
  );
}
