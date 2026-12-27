import type { ReactNode } from 'react';
import { messages } from '../messages';
import { IconButton } from './Button';
import { Icon } from './Icon';

type Kind = 'info' | 'success' | 'warning' | 'danger';

/**
 * An answer to what the person did. It stays until she closes it or acts:
 * nothing disappears by itself. A failure interrupts; the rest waits its turn.
 */
export function Message({
  kind,
  title,
  children,
  bodyId,
  onClose,
}: {
  kind: Kind;
  title?: string;
  children?: ReactNode;
  /** Names the text, for a control that is described by it. */
  bodyId?: string;
  onClose?: () => void;
}) {
  return (
    <div className={`message message--${kind}`} role={kind === 'danger' ? 'alert' : 'status'}>
      <Icon name={kind} />
      <div className="message__body" id={bodyId}>
        <span className="visually-hidden">{messages.message[kind]}</span>
        {title && <p className="message__title">{title}</p>}
        {children}
      </div>
      {onClose && <IconButton icon="close" label={messages.message.close} onClick={onClose} />}
    </div>
  );
}
