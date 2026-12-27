import { useId, useLayoutEffect, useRef, type ReactNode, type RefObject } from 'react';
import { messages } from '../messages';
import { Button } from './Button';
import { Message } from './Message';

/**
 * A question on top of the screen. Render it only while it is open. The
 * browser keeps the focus inside and gives it back to where it was; Escape
 * closes it, a click outside does not.
 */
export function Dialog({
  title,
  children,
  actions,
  onClose,
  initialFocus,
  role = 'dialog',
}: {
  /** A name from a file or from the person goes inside `<bdi>`. */
  title: ReactNode;
  children: ReactNode;
  actions: ReactNode;
  onClose: () => void;
  /** Where the focus starts; without it, the first control. */
  initialFocus?: RefObject<HTMLElement | null>;
  role?: 'dialog' | 'alertdialog';
}) {
  const id = useId();
  const dialog = useRef<HTMLDialogElement>(null);

  useLayoutEffect(() => {
    const element = dialog.current!;
    element.showModal();
    initialFocus?.current?.focus();
    // Taller than the window, it still starts at its title.
    element.scrollTop = 0;
    return () => element.close();
  }, [initialFocus]);

  return (
    <dialog
      ref={dialog}
      className="dialog"
      role={role}
      aria-labelledby={id}
      aria-describedby={role === 'alertdialog' ? `${id}-text` : undefined}
      onCancel={(event) => {
        // The screen decides whether it closes, not the browser.
        event.preventDefault();
        onClose();
      }}
    >
      <div className="dialog__content">
        <h2 className="dialog__title" id={id}>
          {title}
        </h2>
        <div className="dialog__body" id={`${id}-text`}>
          {children}
        </div>
        <div className="dialog__actions">{actions}</div>
      </div>
    </dialog>
  );
}

/** Asks before something that cannot be undone. The focus starts on cancel. */
export function ConfirmDialog({
  title,
  children,
  confirmLabel,
  busyLabel,
  busy = false,
  waiting = false,
  error,
  onConfirm,
  onCancel,
}: {
  title: ReactNode;
  /** Exactly what will happen, with names and numbers. */
  children: ReactNode;
  /** The verb and its object: "Eliminar importação", never "OK". */
  confirmLabel: string;
  busyLabel?: string;
  busy?: boolean;
  /** What will happen is not known yet. */
  waiting?: boolean;
  error?: string;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const cancel = useRef<HTMLButtonElement>(null);
  const close = () => {
    if (!busy) {
      onCancel();
    }
  };
  return (
    <Dialog
      title={title}
      role="alertdialog"
      onClose={close}
      initialFocus={cancel}
      actions={
        <>
          <Button ref={cancel} onClick={close} disabled={busy}>
            {messages.dialog.cancel}
          </Button>
          <Button variant="danger" waiting={waiting} busy={busy} busyLabel={busyLabel} onClick={onConfirm}>
            {confirmLabel}
          </Button>
        </>
      }
    >
      {children}
      {error && <Message kind="danger">{error}</Message>}
    </Dialog>
  );
}
