import { getStorageLocation } from '../../api/client';
import { Failure } from '../../components/Failure';
import { Message } from '../../components/Message';
import { Panel } from '../../components/Panel';
import { useFocusMain } from '../../components/Shell';
import { messages } from '../../messages';
import { useAnswer } from '../answer';

const copy = messages.settings.location;

/** The folder of the data, how to copy it, and who else can read it. */
export function LocationPanel() {
  const focusMain = useFocusMain();
  const { value, failed, again } = useAnswer(getStorageLocation);
  return (
    <Panel heading={copy.heading}>
      {failed && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            again();
          }}
        />
      )}
      {(value || !failed) && (
        <dl className="location" aria-busy={!value || undefined}>
          <dt>{copy.folder}</dt>
          <dd>{value ? <bdi>{value.location}</bdi> : <span className="skeleton" />}</dd>
        </dl>
      )}
      {value?.folder_readable_by_others && <Message kind="warning" title={copy.readable} />}
      <div className="settings__text">
        <p>{copy.backup}</p>
        <p>{copy.noSync}</p>
      </div>
    </Panel>
  );
}
