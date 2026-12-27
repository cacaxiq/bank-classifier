import { Page } from '../components/Page';
import { messages } from '../messages';
import { DeletionPanel } from './settings/DeletionPanel';
import { LocationPanel } from './settings/LocationPanel';

/** Where the data is and how to copy it; then, how to delete all of it. */
export function SettingsScreen() {
  return (
    <Page heading={messages.settings.title}>
      <LocationPanel />
      <DeletionPanel />
    </Page>
  );
}
