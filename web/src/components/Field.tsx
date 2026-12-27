import { useId, type ComponentProps, type ReactNode } from 'react';
import { formatFileSize } from '../format';
import { messages } from '../messages';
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

/**
 * The browser's own file input, invisible over a field that says in pt-PT
 * what is chosen: its own text would be in the language of the browser.
 */
export function FileField({
  label,
  hint,
  error,
  file,
  onChoose,
  ...input
}: Common &
  Omit<ComponentProps<'input'>, Described | 'type' | 'value' | 'onChange'> & {
    file: File | undefined;
    onChoose: (file: File | undefined) => void;
  }) {
  const id = useId();
  const described = describe(id, { label, hint, error });
  return (
    <Frame id={id} label={label} hint={hint} error={error}>
      <div className={file ? 'file file--chosen' : 'file'}>
        <input
          {...input}
          {...described}
          type="file"
          className="file__input"
          aria-describedby={[described['aria-describedby'], `${id}-file`].filter(Boolean).join(' ')}
          onChange={(event) => onChoose(event.target.files?.[0])}
        />
        <Icon name="file" />
        <span className="file__chosen" id={`${id}-file`}>
          {file ? (
            <>
              <bdi className="file__name">{file.name}</bdi>{' '}
              <span className="file__size">{formatFileSize(file.size)}</span>
            </>
          ) : (
            messages.file.none
          )}
        </span>
        <span className="file__action" aria-hidden="true">
          {file ? messages.file.change : messages.file.choose}
        </span>
      </div>
    </Frame>
  );
}

/**
 * One thing to confirm: the box and its label are pressed as one. What it
 * confirms is said right before it, in the element named by `describedBy`.
 */
export function CheckboxField({
  label,
  describedBy,
  ...input
}: {
  label: string;
  describedBy?: string;
} & Omit<ComponentProps<'input'>, Described | 'type'>) {
  return (
    <label className="checkbox">
      <input {...input} type="checkbox" className="checkbox__box" aria-describedby={describedBy} />
      <span>{label}</span>
    </label>
  );
}

/**
 * One of a few options, all of them in sight. The browser's own radio
 * buttons: one stop of the keyboard, and the arrows choose.
 */
export function ChoiceField<Value extends string>({
  label,
  hint,
  options,
  value,
  disabled,
  onChoose,
}: {
  label: string;
  hint?: string;
  options: readonly { value: Value; label: string }[];
  /** Undefined while she has not chosen. */
  value: Value | undefined;
  disabled?: boolean;
  onChoose: (value: Value) => void;
}) {
  const name = useId();
  return (
    <fieldset className="field choice" disabled={disabled} aria-describedby={hint && `${name}-hint`}>
      <legend className="field__label">{label}</legend>
      {hint && (
        <p className="field__hint" id={`${name}-hint`}>
          {hint}
        </p>
      )}
      <div className="choice__options">
        {options.map((option) => (
          <label key={option.value} className="choice__option">
            <input
              type="radio"
              name={name}
              value={option.value}
              checked={option.value === value}
              onChange={() => onChoose(option.value)}
            />
            <span>{option.label}</span>
          </label>
        ))}
      </div>
    </fieldset>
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
