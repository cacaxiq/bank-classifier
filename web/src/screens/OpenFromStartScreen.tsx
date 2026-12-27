import { Screen } from '../components/Screen';
import { messages } from '../messages';

/** Shown when this tab has no valid start-up token. */
export function OpenFromStartScreen() {
  return (
    <Screen heading={messages.openFromStart.title}>
      <p>{messages.openFromStart.hint}</p>
    </Screen>
  );
}
