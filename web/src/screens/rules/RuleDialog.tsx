import { useEffect, useId, useLayoutEffect, useRef, useState, type FormEvent } from 'react';
import {
  ApiFailure,
  createRule,
  previewRule,
  type RuleDirection,
  type RuleOutcome,
  type RulePreview,
  type RuleProposal,
} from '../../api/client';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { ChoiceField, TextField } from '../../components/Field';
import { Message } from '../../components/Message';
import { messages } from '../../messages';
import { RulePreviewBlock } from './RulePreviewBlock';

const copy = messages.rules;

/** The limits of the contract. */
const TEXT_MIN_LENGTH = 3;
const TEXT_MAX_LENGTH = 100;
/** How long typing has to stop before the numbers are asked for. */
const TYPING_PAUSE_MS = 250;

const DIRECTIONS: readonly RuleDirection[] = ['in', 'out', 'both'];

/** Accents and spaces are not what the application counts. */
const isTooShort = (text: string) =>
  [...text.normalize('NFD').replace(/\p{M}/gu, '').trim().replace(/\s+/g, ' ')].length < TEXT_MIN_LENGTH;

/** Why the text cannot be a rule yet; undefined when it can. */
function problemOf(text: string): 'too-short' | 'no-letters' | undefined {
  if (isTooShort(text)) {
    return 'too-short';
  }
  return /[\p{L}\p{N}]/u.test(text) ? undefined : 'no-letters';
}

/** Without its numbers when they are too old to be shown. */
export type OfferedRule = Omit<RuleProposal, 'preview'> & { preview?: RulePreview };

/** The numbers of the rule as it is written, asked for once typing stops. */
function usePreview(proposal: OfferedRule, text: string, direction: RuleDirection) {
  const [answer, setAnswer] = useState({
    ...proposal,
    // No rule has an empty text, so without numbers the one written is asked for.
    text: proposal.preview ? proposal.text : '',
    failed: false,
  });
  const first = answer.preview === undefined;
  const problem = problemOf(text);
  const answered = answer.text === text && answer.direction === direction;

  useEffect(() => {
    if (problem || answered) {
      return;
    }
    let current = true;
    const timer = setTimeout(() => {
      previewRule({ text, direction }).then(
        // An answer to an earlier text or direction is dropped.
        (preview) => current && setAnswer({ text, direction, preview, failed: false }),
        () => current && setAnswer((last) => ({ ...last, text, direction, failed: true })),
      );
    }, first ? 0 : TYPING_PAUSE_MS);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [text, direction, problem, answered, first]);

  const state = problem ?? (!answered ? 'asking' : answer.failed ? 'failed' : 'ready');
  return {
    preview: answer.preview,
    state,
    again: () => setAnswer((last) => ({ ...last, text: '', failed: false })),
  } as const;
}

/**
 * Offers a rule made from the movement just corrected. Whoever opens it is
 * told how it ended; the correction itself is already saved.
 */
export function RuleDialog({
  description,
  proposal,
  category,
  onDeclined,
  onCreated,
}: {
  /** Of the movement just corrected. */
  description: string;
  proposal: OfferedRule;
  /** The one she has just chosen. */
  category: { id: string; name: string };
  onDeclined: () => void;
  onCreated: (outcome: RuleOutcome) => void;
}) {
  const form = useId();
  const field = useRef<HTMLInputElement>(null);
  const [text, setText] = useState(proposal.text);
  const [direction, setDirection] = useState(proposal.direction);
  const [textError, setTextError] = useState<string>();
  const [failed, setFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const { preview, state, again } = usePreview(proposal, text, direction);

  // Shortening starts at the end of the text.
  useLayoutEffect(() => {
    field.current!.setSelectionRange(proposal.text.length, proposal.text.length);
  }, [proposal]);

  function refuseText(reason: string) {
    setTextError(reason);
    field.current?.focus();
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    setFailed(false);
    const problem = problemOf(text);
    if (problem) {
      refuseText(problem === 'too-short' ? copy.tooShort : copy.noLetters);
      return;
    }
    setTextError(undefined);
    setBusy(true);
    let outcome: RuleOutcome;
    try {
      outcome = await createRule({ text, direction, category_id: category.id });
    } catch (failure) {
      setBusy(false);
      if (failure instanceof ApiFailure && failure.code === 'rule_text_too_short') {
        refuseText(copy.tooShort);
      } else {
        setFailed(true);
      }
      return;
    }
    onCreated(outcome);
  }

  const decline = () => {
    if (!busy) {
      onDeclined();
    }
  };
  return (
    <Dialog
      title={copy.proposal.title}
      onClose={decline}
      initialFocus={field}
      actions={
        <>
          <Button onClick={decline} disabled={busy}>
            {copy.proposal.decline}
          </Button>
          <Button type="submit" form={form} variant="primary" busy={busy} busyLabel={copy.proposal.submitting}>
            {copy.proposal.submit}
          </Button>
        </>
      }
    >
      <div className="corrected">
        <p className="note">{copy.proposal.corrected}</p>
        <p>
          <bdi className="clamped" title={description}>
            {description}
          </bdi>
        </p>
      </div>
      <form id={form} className="rule-form" noValidate onSubmit={submit}>
        <TextField
          ref={field}
          label={copy.proposal.text}
          error={textError}
          value={text}
          maxLength={TEXT_MAX_LENGTH}
          readOnly={busy}
          onChange={(event) => setText(event.target.value)}
          onKeyDown={(event) => {
            // The Enter that chose the category, still held, confirms nothing.
            if (event.key === 'Enter' && event.repeat) {
              event.preventDefault();
            }
          }}
        />
        <ChoiceField
          label={copy.direction.label}
          options={DIRECTIONS.map((value) => ({ value, label: copy.direction[value] }))}
          value={direction}
          disabled={busy}
          onChoose={setDirection}
        />
      </form>
      <RulePreviewBlock preview={preview} categoryName={category.name} state={state} onRetry={again} />
      {failed && (
        <Message kind="danger">
          <p>{copy.proposal.failed}</p>
        </Message>
      )}
    </Dialog>
  );
}
