import type { Rule } from '../../api/client';
import { FilledText } from '../../components/FilledText';
import { messages } from '../../messages';

/** A text of the catalogue about one rule, with its text and its category in the place `{rule}`. */
export function NamedRule({ text, rule }: { text: string; rule: Pick<Rule, 'text' | 'category_name'> }) {
  return (
    <FilledText
      text={text}
      values={{
        rule: (
          <FilledText
            text={messages.rules.named}
            values={{ text: <bdi>{rule.text}</bdi>, category: <bdi>{rule.category_name}</bdi> }}
          />
        ),
      }}
    />
  );
}
