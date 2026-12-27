import { useRef, useState, type FormEvent } from 'react';
import { ApiFailure, previewStatement, type Account, type ImportPreview, type Statement } from '../../api/client';
import { Button } from '../../components/Button';
import { FileField, SelectField } from '../../components/Field';
import { Message } from '../../components/Message';
import { Panel } from '../../components/Panel';
import { messages } from '../../messages';
import { fileProblem } from './problems';
import { focusInSight } from '../../components/focus';

const copy = messages.import.file;

/** The limit of the contract. A larger file is not sent (SP-003/TC-6). */
const FILE_MAX_BYTES = 10 * 1024 * 1024;

/** What the browser suggests. The application decides, by the content. */
const ACCEPTED = [
  '.csv',
  '.xlsx',
  '.xls',
  'text/csv',
  'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  'application/vnd.ms-excel',
].join();

type Errors = { account?: string; file?: string; step?: string };

/** The file as it is now, in memory, so that every step sends the same one. */
async function inMemory(file: File): Promise<File> {
  return new File([await file.arrayBuffer()], file.name);
}

export function FileStep({
  accounts,
  accountId: asked,
  done,
  disabled,
  onChange,
  onRead,
}: {
  accounts: readonly Account[];
  /** The one she comes from, if it is there. */
  accountId?: string;
  /** The next step is open: the main action is there. */
  done: boolean;
  disabled: boolean;
  /** What was read is not of this choice any more. */
  onChange: () => void;
  onRead: (statement: Statement, preview: ImportPreview) => void;
}) {
  const accountField = useRef<HTMLSelectElement>(null);
  const fileField = useRef<HTMLInputElement>(null);
  const [accountId, setAccountId] = useState(
    () => (accounts.length === 1 ? accounts[0] : accounts.find(({ id }) => id === asked))?.id ?? '',
  );
  const [file, setFile] = useState<File>();
  const [errors, setErrors] = useState<Errors>({});
  const [busy, setBusy] = useState(false);
  // An answer to an earlier choice is dropped.
  const attempt = useRef(0);

  function changed() {
    attempt.current += 1;
    setBusy(false);
    onChange();
  }

  function choose(chosen: File | undefined) {
    changed();
    setFile(chosen);
    const tooLarge = chosen !== undefined && chosen.size > FILE_MAX_BYTES;
    setErrors({ ...errors, step: undefined, file: tooLarge ? messages.import.problems.file_too_large : undefined });
  }

  function refuse(found: Errors) {
    setErrors(found);
    focusInSight((found.account ? accountField : fileField).current);
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    const missing: Errors = {
      account: accountId === '' ? copy.accountMissing : undefined,
      file: file === undefined ? copy.missing : undefined,
    };
    if (file !== undefined && file.size > FILE_MAX_BYTES) {
      missing.file = messages.import.problems.file_too_large;
    }
    if (missing.account || missing.file || file === undefined) {
      refuse(missing);
      return;
    }
    changed();
    setErrors({});
    setBusy(true);
    const current = attempt.current;
    const stillCurrent = () => current === attempt.current;

    let statement: Statement;
    try {
      statement = { accountId, file: await inMemory(file) };
    } catch {
      if (stillCurrent()) {
        // The browser does not tell when the same file is chosen again.
        fileField.current!.value = '';
        setBusy(false);
        setFile(undefined);
        refuse({ file: copy.changed });
      }
      return;
    }
    try {
      const preview = await previewStatement(statement);
      if (stillCurrent()) {
        onRead(statement, preview);
      }
    } catch (failure) {
      if (stillCurrent()) {
        const problem = fileProblem(failure, file.name);
        if (problem) {
          refuse({ file: problem });
        } else if (failure instanceof ApiFailure && failure.code === 'not_found') {
          refuse({ account: copy.accountGone });
        } else {
          setErrors({ step: messages.errors.unexpected });
        }
      }
    }
    if (stillCurrent()) {
      setBusy(false);
    }
  }

  return (
    <Panel heading={copy.heading}>
      <form className="step" noValidate onSubmit={submit}>
        <div className="fields fields--2">
          <SelectField
            ref={accountField}
            label={copy.account}
            hint={copy.accountHint}
            error={errors.account}
            value={accountId}
            disabled={disabled}
            onChange={(event) => {
              changed();
              setAccountId(event.target.value);
              setErrors({ ...errors, account: undefined, step: undefined });
            }}
          >
            {accountId === '' && <option value="">{copy.chooseAccount}</option>}
            {accounts.map(({ id, name }) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </SelectField>
          <FileField
            ref={fileField}
            label={copy.field}
            hint={copy.hint}
            error={errors.file}
            accept={ACCEPTED}
            file={file}
            disabled={disabled}
            onChoose={choose}
          />
        </div>
        {errors.step && (
          <Message kind="danger">
            <p>{errors.step}</p>
          </Message>
        )}
        <div>
          <Button
            type="submit"
            variant={done ? 'secondary' : 'primary'}
            busy={busy}
            busyLabel={copy.submitting}
            disabled={disabled}
          >
            {copy.submit}
          </Button>
        </div>
      </form>
    </Panel>
  );
}
