import { expect, test } from 'vitest';
import { messages } from './index';

function texts(node: unknown, path = ''): [string, unknown][] {
  if (typeof node !== 'object' || node === null) {
    return [[path, node]];
  }
  return Object.entries(node).flatMap(([key, value]) => texts(value, path ? `${path}.${key}` : key));
}

test('the catalogue is complete: every entry is a non-empty, trimmed text', () => {
  const entries = texts(messages);
  expect(entries.length).toBeGreaterThan(0);
  for (const [path, text] of entries) {
    expect(text, path).toBeTypeOf('string');
    expect(text, path).toMatch(/^\S(.*\S)?$/s);
  }
});

test('the catalogue holds the wording fixed by SP-001', () => {
  expect(messages.product.name).toBe('Classificador Bancário');
  expect(messages.home.ready).toBe('A aplicação está pronta.');
  expect(messages.openFromStart.title).toBe(
    'Abra a aplicação a partir do endereço mostrado no arranque.',
  );
  expect(messages.notResponding.title).toBe('A aplicação deixou de responder — volte a iniciá-la.');
});
