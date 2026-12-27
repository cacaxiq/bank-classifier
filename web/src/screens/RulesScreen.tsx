import { useEffect, useRef, useState } from 'react';
import {
  ApiFailure,
  deleteRule,
  listCategories,
  listRules,
  type LeftByHand as Left,
  type Rule,
  type RuleOutcome,
} from '../api/client';
import { Button } from '../components/Button';
import { Failure } from '../components/Failure';
import { focusIsLost, restOnHeading } from '../components/focus';
import { Message } from '../components/Message';
import { Page } from '../components/Page';
import { useFocusMain } from '../components/Shell';
import { formatCounted } from '../format';
import { messages } from '../messages';
import { useAnswer } from './answer';
import { LeftByHand } from './rules/LeftByHand';
import { NamedRule } from './rules/NamedRule';
import { RuleDeletion } from './rules/RuleDeletion';
import { RuleEditor } from './rules/RuleEditor';
import { RuleSavedMessage } from './rules/RuleSavedMessage';
import { RulesPanel } from './rules/RulesPanel';

const copy = messages.rules;

type Open = { task: 'create' } | { task: 'change' | 'delete'; rule: Rule };
type Done =
  /** `before`: the rule as it was, when it is not a new one. */
  | { saved: RuleOutcome; before: Rule | undefined }
  | { deleted: Rule; changed: number; left: Left | undefined }
  | 'gone';

/** Every rule, in the order in which they win: seen, created, changed and deleted. */
export function RulesScreen() {
  const focusMain = useFocusMain();
  const rules = useAnswer(listRules);
  const categories = useAnswer(listCategories);
  const [open, setOpen] = useState<Open>();
  const [done, setDone] = useState<{ what: Done; key: number }>();
  const [deleting, setDeleting] = useState<'busy' | 'failed'>();
  const heading = useRef<HTMLHeadingElement>(null);
  const list = useRef<HTMLDivElement>(null);
  /** The rule worked on, then those after it, then those before. */
  const place = useRef<readonly string[]>([]);
  /** She opened something here: until then the focus is not ours to move. */
  const acted = useRef(false);
  /** What had the focus went away with the rule. */
  const leaving = useRef(false);

  function buttonOf(id: string) {
    return list.current?.querySelector<HTMLElement>(`[data-rule="${CSS.escape(id)}"]`) ?? undefined;
  }

  function start(next: Open) {
    if (next.task === 'create') {
      place.current = [];
    } else {
      const ids = [...(list.current?.querySelectorAll<HTMLElement>('[data-rule]') ?? [])].map(
        (button) => button.dataset.rule!,
      );
      const index = ids.indexOf(next.rule.id);
      place.current = [...ids.slice(index), ...ids.slice(0, index).reverse()];
    }
    acted.current = true;
    setDeleting(undefined);
    setOpen(next);
  }
  function finish(what: Done) {
    setOpen(undefined);
    setDone((last) => ({ what, key: (last?.key ?? 0) + 1 }));
    rules.again();
  }

  // The browser gives the focus back to the button that opened the dialog.
  // When its row has gone, or is about to, the focus rests on the heading.
  useEffect(() => {
    if (open || !acted.current || !(leaving.current || focusIsLost())) {
      return;
    }
    const [same] = place.current.map(buttonOf);
    if (same && !leaving.current) {
      same.focus({ preventScroll: true });
    } else {
      restOnHeading(heading.current, () => place.current.map(buttonOf).find((button) => button !== undefined));
    }
    leaving.current = false;
  }, [open, done, rules.value]);

  async function remove(rule: Rule) {
    setDeleting('busy');
    let deletion: Awaited<ReturnType<typeof deleteRule>>;
    try {
      deletion = await deleteRule(rule.id);
    } catch (failure) {
      if (failure instanceof ApiFailure && failure.code === 'not_found') {
        gone();
      } else {
        setDeleting('failed');
      }
      return;
    }
    leaving.current = true;
    rules.update((all) => all.filter(({ id }) => id !== rule.id));
    finish({ deleted: rule, changed: deletion.changed_count, left: deletion.left_by_hand });
  }
  function gone() {
    leaving.current = true;
    finish('gone');
  }

  const uncategorized = categories.value?.find(({ kind }) => kind === 'uncategorized');
  return (
    <Page
      heading={copy.title}
      lede={copy.lede}
      actions={
        <Button
          variant="primary"
          icon="plus"
          disabled={!categories.value}
          onClick={() => start({ task: 'create' })}
        >
          {copy.create}
        </Button>
      }
    >
      {(categories.failed || rules.failed) && (
        <Failure
          onRetry={() => {
            // The button pressed is about to go away.
            focusMain();
            [categories, rules].filter(({ failed }) => failed).forEach(({ again }) => again());
          }}
        />
      )}
      {(rules.value || rules.asking) && (
        <RulesPanel
          rules={rules.value}
          categories={categories.value?.filter(({ id }) => id !== uncategorized?.id)}
          refreshing={rules.asking}
          headingRef={heading}
          listRef={list}
          notice={done && <DoneMessage key={done.key} done={done.what} onClose={() => setDone(undefined)} />}
          onChange={(rule) => start({ task: 'change', rule })}
          onDelete={(rule) => start({ task: 'delete', rule })}
        />
      )}
      {open && open.task !== 'delete' && categories.value && (
        <RuleEditor
          rule={open.task === 'change' ? open.rule : undefined}
          categories={categories.value}
          onSaved={(saved) => {
            const before = open.task === 'change' ? open.rule : undefined;
            rules.update((all) =>
              before ? all.map((rule) => (rule.id === saved.rule.id ? saved.rule : rule)) : [...all, saved.rule],
            );
            finish({ saved, before });
          }}
          onCancel={() => setOpen(undefined)}
          onGone={gone}
        />
      )}
      {open?.task === 'delete' && (
        <RuleDeletion
          rule={open.rule}
          state={deleting}
          onRead={rules.update}
          onConfirm={() => void remove(open.rule)}
          onCancel={() => setOpen(undefined)}
          onGone={gone}
        />
      )}
    </Page>
  );
}

function DoneMessage({ done, onClose }: { done: Done; onClose: () => void }) {
  if (done === 'gone') {
    return <Message kind="info" title={copy.gone} onClose={onClose} />;
  }
  if ('deleted' in done) {
    return (
      <Message
        kind={done.left ? 'warning' : 'success'}
        title={
          <NamedRule
            text={done.changed === 0 ? copy.deletion.doneNothing : formatCounted(done.changed, copy.deletion.done)}
            rule={done.deleted}
          />
        }
        onClose={onClose}
      >
        {done.left ? <LeftByHand left={done.left} of={done.deleted} /> : <p>{copy.deletion.byHand}</p>}
      </Message>
    );
  }
  return <RuleSavedMessage outcome={done.saved} before={done.before} onClose={onClose} />;
}
