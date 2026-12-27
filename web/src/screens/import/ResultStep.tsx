import type { ImportResult } from '../../api/client';
import { Button, ButtonLink } from '../../components/Button';
import { Message } from '../../components/Message';
import { formatCounted } from '../../format';
import { messages } from '../../messages';
import { NotRemembered } from './Confirmation';
import { RejectedTable } from './LeftOut';
import { Step } from './Step';

const { result: copy } = messages.import;

const BETWEEN_CELLS = ' · ';

export function ResultStep({ result, onAgain }: { result: ImportResult; onAgain: () => void }) {
  const { import: stored, rejected_rows: rejected } = result;
  return (
    <Step heading={copy.heading}>
      <Message
        kind={stored.added_count > 0 ? 'success' : 'info'}
        title={stored.added_count > 0 ? formatCounted(stored.added_count, copy.imported) : copy.nothingNew}
      >
        <p>
          {copy.account} <bdi>{`«${stored.account_name}»`}</bdi>
          {BETWEEN_CELLS}
          {copy.file} <bdi>{`«${stored.file_name}»`}</bdi>
        </p>
        {stored.skipped_count > 0 && <p>{formatCounted(stored.skipped_count, copy.skipped)}</p>}
      </Message>
      {result.mapping_not_remembered && <NotRemembered reason={result.mapping_not_remembered} />}
      {rejected.length > 0 && <RejectedTable caption={formatCounted(rejected.length, copy.leftOut)} rows={rejected} />}
      <div className="step__actions">
        <ButtonLink to="/movimentos">{copy.transactions}</ButtonLink>
        <Button onClick={onAgain}>{copy.again}</Button>
      </div>
    </Step>
  );
}
