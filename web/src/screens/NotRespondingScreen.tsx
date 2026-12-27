import { Screen } from '../components/Screen';
import { messages } from '../messages';

/** Shown when the application gives no answer. */
export function NotRespondingScreen() {
  return <Screen heading={messages.notResponding.title} />;
}
