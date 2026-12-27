import { useId, type ComponentProps, type ReactNode } from 'react';
import { Icon } from './Icon';

type Common = {
  label: string;
  hint?: string;
  /** What is wrong and how to fix it. Announced, and read with the field. */
  error?: string;
};
type Described = 'id' | 'className' | 'children' | 'aria-invalid' | 'aria-describedby';

function Frame({
  id,
  label,
  hint,
  error,
  children,
}: Common & { id: string; children: ReactNode }) {
  return (
    <div className="field">
      <label className="field__label" htmlFor={id}>
        {label}
      </label>
      {hint && (
        <p className="field__hint" id={`${id}-hint`}>
          {hint}
        </p>
      )}
      {children}
      {error && (
        <p className="field__error" id={`${id}-error`} role="alert">
          <Icon name="danger" />
          <span>{error}</span>
        </p>
      )}
    </div>
  );
}

function describe(id: string, { hint, error }: Common) {
  const parts = [hint && `${id}-hint`, error && `${id}-error`].filter(Boolean);
  return {
    id,
    className: 'field__control',
    'aria-invalid': error ? true : undefined,
    'aria-describedby': parts.length > 0 ? parts.join(' ') : undefined,
  };
}

export function TextField({
  label,
  hint,
  error,
  ...input
}: Common & Omit<ComponentProps<'input'>, Described>) {
  const id = useId();
  return (
    <Frame id={id} label={label} hint={hint} error={error}>
      <input type="text" autoComplete="off" {...input} {...describe(id, { label, hint, error })} />
    </Frame>
  );
}

/** Its options are `option` and `optgroup` elements. */
export function SelectField({
  label,
  hint,
  error,
  children,
  ...select
}: Common & Omit<ComponentProps<'select'>, Described> & { children: ReactNode }) {
  const id = useId();
  return (
    <Frame id={id} label={label} hint={hint} error={error}>
      <div className="field__select">
        <select {...select} {...describe(id, { label, hint, error })}>
          {children}
        </select>
        <Icon name="chevron" />
      </div>
    </Frame>
  );
}
