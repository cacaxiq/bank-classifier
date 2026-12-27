import { Screen } from '../components/Screen';
import { messages } from '../messages';

export function HomeScreen() {
  return (
    <Screen heading={messages.product.name}>
      <p>{messages.home.ready}</p>
    </Screen>
  );
}
