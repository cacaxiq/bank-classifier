import { messages } from '../messages';
import { Button } from './Button';
import { Message } from './Message';

/** Something could not be read: says so, and asks for it again. */
export function Failure({ onRetry }: { onRetry: () => void }) {
  return (
    <>
      <Message kind="danger">
        <p>{messages.errors.unexpected}</p>
      </Message>
      <div>
        <Button onClick={onRetry}>{messages.errors.retry}</Button>
      </div>
    </>
  );
}
