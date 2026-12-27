import { Screen } from '../components/Screen';
import { messages } from '../messages';

const copy = messages.notResponding;

/**
 * Shown when the application gives no answer. It has nothing to press: the
 * address and the token change at each start, so this page is over.
 */
export function NotRespondingScreen() {
  return (
    <Screen heading={copy.title}>
      <p>{copy.newAddress}</p>
      <p>{copy.importing}</p>
    </Screen>
  );
}
