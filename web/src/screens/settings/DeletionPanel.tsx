import { useId, useState } from 'react';
import { useNavigate } from 'react-router';
import { deleteAllData } from '../../api/client';
import { Button } from '../../components/Button';
import { TextField } from '../../components/Field';
import { Message } from '../../components/Message';
import { Panel } from '../../components/Panel';
import { messages } from '../../messages';
import { firstRunAfter, HOME_PATH } from '../deleted';

const copy = messages.settings.deletion;

function Things({ heading, things }: { heading: string; things: readonly string[] }) {
  const id = useId();
  return (
    <div>
      <h3 className="things__heading" id={id}>
        {heading}
      </h3>
      <ul aria-labelledby={id}>
        {things.map((thing) => (
          <li key={thing}>{thing}</li>
        ))}
      </ul>
    </div>
  );
}

/**
 * Everything goes: what that is, what stays, how to keep a copy first, and a
 * word to type. It is not a form: Enter in the field sends nothing, and only
 * the button deletes.
 */
export function DeletionPanel() {
  const navigate = useNavigate();
  const [word, setWord] = useState('');
  const [state, setState] = useState<'busy' | 'failed'>();
  const confirmed = word === copy.word;

  async function deleteAll() {
    setState('busy');
    try {
      await deleteAllData();
    } catch {
      setState('failed');
      return;
    }
    // Also when she is on another screen by now: what it shows is gone.
    void navigate(HOME_PATH, { replace: true, state: firstRunAfter('everything') });
  }

  return (
    <Panel heading={copy.heading}>
      <div className="things">
        <Things heading={copy.goes} things={copy.going} />
        <Things heading={copy.stays} things={copy.staying} />
      </div>
      <p className="settings__text">{copy.copyFirst}</p>
      <div className="settings__confirm">
        <TextField
          label={copy.confirm}
          hint={copy.confirmHint}
          value={word}
          readOnly={state === 'busy'}
          autoCapitalize="characters"
          spellCheck={false}
          onChange={({ target }) => setWord(target.value)}
        />
        {state === 'failed' && <Message kind="danger">{copy.failed}</Message>}
        <p className="visually-hidden" role="status">
          {confirmed && copy.ready}
        </p>
        <div>
          <Button
            variant="danger"
            disabled={!confirmed}
            busy={state === 'busy'}
            busyLabel={copy.submitting}
            onClick={() => void deleteAll()}
          >
            {copy.submit}
          </Button>
        </div>
      </div>
    </Panel>
  );
}
