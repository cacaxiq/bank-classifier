import { Fragment, useId, useState } from 'react';
import type { HeaderCandidate } from '../../api/client';
import { Button } from '../../components/Button';
import { Message } from '../../components/Message';
import { fillText } from '../../format';
import { messages } from '../../messages';

const copy = messages.import.columns.header;
const BETWEEN_CELLS = ' · ';

/**
 * Behind one question, the lines that can hold the names of the columns. The
 * one in use is marked; another one reads the file again, and the focus stays
 * on the list. The digits come from the application already hidden.
 */
export function HeaderRow({
  candidates,
  row,
  reading,
  announced,
  problem,
  disabled,
  onChoose,
}: {
  candidates: readonly HeaderCandidate[];
  /** The line in use, or the one the file is being read with. */
  row: number;
  /** The file is being read with that line. */
  reading: boolean;
  /** She chose the line in use: it is said. */
  announced: boolean;
  /** Why the file was not read with the last line she chose. */
  problem: string | undefined;
  disabled: boolean;
  onChoose: (row: number) => void;
}) {
  const [open, setOpen] = useState(false);
  const id = useId();
  const others = candidates.some(({ row_number }) => row_number !== row);
  return (
    <div className="header-row">
      <div>
        <Button variant="quiet" aria-expanded={open} aria-controls={open ? id : undefined} onClick={() => setOpen(!open)}>
          {copy.wrong}
        </Button>
      </div>
      {open && (
        <div id={id} className="header-row__list">
          {others ? (
            <fieldset className="field choice" disabled={disabled} aria-describedby={`${id}-hint`}>
              <legend className="field__label">{copy.label}</legend>
              <p className="field__hint" id={`${id}-hint`}>
                {copy.hint}
              </p>
              <div className="choice__options">
                {candidates.map(({ row_number, cells }) => (
                  <label key={row_number} className="choice__option">
                    <input
                      type="radio"
                      name={id}
                      value={row_number}
                      checked={row_number === row}
                      onChange={() => onChoose(row_number)}
                    />
                    <span className="long-text">
                      <span className="header-row__line">{fillText(copy.line, { row: String(row_number) })}</span>{' '}
                      <Cells cells={cells} />
                    </span>
                  </label>
                ))}
              </div>
            </fieldset>
          ) : (
            <p>{copy.none}</p>
          )}
          {others && (
            <p className="note" role="status">
              {reading ? copy.reading : announced && fillText(copy.changed, { row: String(row) })}
            </p>
          )}
          {problem && (
            <Message kind="danger">
              <p>{problem}</p>
            </Message>
          )}
        </div>
      )}
    </div>
  );
}

const Cells = ({ cells }: { cells: readonly string[] }) =>
  cells
    .filter((cell) => cell !== '')
    .map((cell, index) => (
      <Fragment key={index}>
        {index > 0 && BETWEEN_CELLS}
        <bdi>{cell}</bdi>
      </Fragment>
    ));
