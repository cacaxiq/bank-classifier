import { useEffect, useId, useLayoutEffect, useRef, useState, type FormEvent, type ReactNode } from 'react';
import {
  ApiFailure,
  previewRule,
  type Category,
  type RuleDirection,
  type RuleInput,
  type RuleOutcome,
  type RulePreview,
} from '../../api/client';
import { Button } from '../../components/Button';
import { CategoryOptions } from '../../components/CategoryOptions';
import { Dialog } from '../../components/Dialog';
import { ChoiceField, SelectField, TextField } from '../../components/Field';
import { Message } from '../../components/Message';
import { messages } from '../../messages';
import { RulePreviewBlock, type PreviewWording } from './RulePreviewBlock';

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

const isGone = (failure: unknown) => failure instanceof ApiFailure && failure.code === 'not_found';

/** How the form starts. `preview` is absent when there are no numbers yet, or they are too old to be shown. */
export type RuleDraft = { text: string; direction: RuleDirection; preview?: RulePreview };

/** For comparing two texts as the application does: without case, accents, repeated spaces or invisible characters. */
const plain = (text: string) =>
  text.normalize('NFD').replace(/[\p{M}\p{Cf}]/gu, '').toUpperCase().replace(/\s+/g, ' ').trim();

/**
 * How many movements leave a rule that changes, when the numbers tell: the
 * preview counts those the changed rule would decide, also the ones it does
 * not decide today. Undefined when some of them can be new to it.
 */
function leavingCount(
  before: RulePreview | undefined,
  now: RulePreview | undefined,
  decided: number | undefined,
  narrower: boolean,
) {
  if (!before || !now || decided === undefined) {
    return undefined;
  }
  return now.applies_count === 0 ? decided : narrower && before.applies_count === decided ? decided - now.applies_count : undefined;
}

/** The numbers of the rule as it is written, asked for once typing stops. */
function usePreview(
  draft: RuleDraft,
  text: string,
  direction: RuleDirection,
  ruleId: string | undefined,
  onGone: (() => void) | undefined,
) {
  const [answer, setAnswer] = useState({
    ...draft,
    // No rule has an empty text, so without numbers the one written is asked for.
    text: draft.preview ? draft.text : '',
    failed: false,
  });
  const first = answer.preview === undefined;
  /** The numbers of the rule as it is. */
  const [original, setOriginal] = useState(draft.preview);
  const problem = problemOf(text);
  const answered = answer.text === text && answer.direction === direction;
  const gone = useRef(onGone);
  useEffect(() => {
    gone.current = onGone;
  });

  useEffect(() => {
    if (problem || answered) {
      return;
    }
    let current = true;
    const timer = setTimeout(() => {
      previewRule({ text, direction, ...(ruleId === undefined ? {} : { rule_id: ruleId }) }).then(
        // An answer to an earlier text or direction is dropped.
        (preview) => {
          if (!current) {
            return;
          }
          setAnswer({ text, direction, preview, failed: false });
          if (text === draft.text && direction === draft.direction) {
            setOriginal(preview);
          }
        },
        (failure: unknown) => {
          if (!current) {
            return;
          }
          if (isGone(failure) && gone.current) {
            gone.current();
          } else {
            setAnswer((last) => ({ ...last, text, direction, failed: true }));
          }
        },
      );
    }, first && text === draft.text ? 0 : TYPING_PAUSE_MS);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [text, direction, problem, answered, first, draft.text, draft.direction, ruleId]);

  const state = problem ?? (!answered ? 'asking' : answer.failed ? 'failed' : 'ready');
  return {
    preview: answer.preview,
    original,
    /** Every movement the text of the numbers matches, the rule as it is matches too. */
    narrower:
      plain(answer.text).includes(plain(draft.text)) &&
      (draft.direction === 'both' || draft.direction === answer.direction),
    state,
    again: () => setAnswer((last) => ({ ...last, text: '', failed: false })),
  } as const;
}

type Wording = {
  title: string;
  text: string;
  textHint?: string;
  submit: string;
  submitting: string;
  cancel: string;
  failed: string;
};

/**
 * The text, the direction and what the rule would do, for a rule offered, a
 * new one and one that changes. It is given the category, or the list to
 * choose it from. Whoever opens it is told how it ended.
 */
export function RuleFormDialog({
  wording,
  previewWording,
  draft,
  category,
  categories,
  ruleId,
  decidedCount,
  above,
  onSave,
  onSaved,
  onCancel,
  onGone,
}: {
  wording: Wording;
  previewWording: PreviewWording;
  draft: RuleDraft;
  /** The one the rule starts with; undefined while none was chosen. */
  category: { id: string; name: string } | undefined;
  /** What it can be changed to; without them the category is settled. */
  categories?: readonly Category[];
  /** Of the rule that changes: its numbers are counted at its own age. */
  ruleId?: string;
  /** How many movements that rule decides today. */
  decidedCount?: number;
  above?: ReactNode;
  onSave: (rule: RuleInput) => Promise<RuleOutcome>;
  onSaved: (outcome: RuleOutcome) => void;
  onCancel: () => void;
  /** The rule that changes is no longer there. */
  onGone?: () => void;
}) {
  const form = useId();
  const field = useRef<HTMLInputElement>(null);
  const select = useRef<HTMLSelectElement>(null);
  const [text, setText] = useState(draft.text);
  const [direction, setDirection] = useState(draft.direction);
  const [chosen, setChosen] = useState(category);
  const [textError, setTextError] = useState<string>();
  const [categoryError, setCategoryError] = useState<string>();
  const [failed, setFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const { preview, original, narrower, state, again } = usePreview(draft, text, direction, ruleId, onGone);

  // Shortening starts at the end of the text.
  useLayoutEffect(() => {
    field.current!.setSelectionRange(draft.text.length, draft.text.length);
  }, [draft]);

  function refuseText(reason: string) {
    setTextError(reason);
    field.current?.focus();
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    setFailed(false);
    const problem = problemOf(text);
    setTextError(undefined);
    setCategoryError(chosen ? undefined : copy.form.categoryMissing);
    if (problem) {
      refuseText(problem === 'too-short' ? copy.tooShort : copy.noLetters);
      return;
    }
    if (!chosen) {
      select.current?.focus();
      return;
    }
    setBusy(true);
    let outcome: RuleOutcome;
    try {
      outcome = await onSave({ text, direction, category_id: chosen.id });
    } catch (failure) {
      setBusy(false);
      if (isGone(failure) && onGone) {
        onGone();
      } else if (failure instanceof ApiFailure && failure.code === 'rule_text_too_short') {
        refuseText(copy.tooShort);
      } else {
        setFailed(true);
      }
      return;
    }
    onSaved(outcome);
  }

  const cancel = () => {
    if (!busy) {
      onCancel();
    }
  };
  return (
    <Dialog
      title={wording.title}
      onClose={cancel}
      initialFocus={field}
      actions={
        <>
          <Button onClick={cancel} disabled={busy}>
            {wording.cancel}
          </Button>
          <Button type="submit" form={form} variant="primary" busy={busy} busyLabel={wording.submitting}>
            {wording.submit}
          </Button>
        </>
      }
    >
      {above}
      <form id={form} className="rule-form" noValidate onSubmit={submit}>
        <TextField
          ref={field}
          label={wording.text}
          hint={wording.textHint}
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
        {categories && (
          <SelectField
            ref={select}
            label={copy.form.category}
            error={categoryError}
            value={chosen?.id ?? ''}
            disabled={busy}
            onChange={({ target }) => {
              setChosen(categories.find(({ id }) => id === target.value));
              setCategoryError(undefined);
            }}
          >
            {!chosen && <option value="">{copy.form.chooseCategory}</option>}
            <CategoryOptions categories={categories.filter(({ kind }) => kind !== 'uncategorized')} />
          </SelectField>
        )}
      </form>
      <RulePreviewBlock
        preview={preview}
        categoryName={chosen?.name}
        state={state}
        wording={previewWording}
        leaving={leavingCount(original, preview, decidedCount, narrower)}
        onRetry={again}
      />
      {failed && (
        <Message kind="danger">
          <p>{wording.failed}</p>
        </Message>
      )}
    </Dialog>
  );
}
