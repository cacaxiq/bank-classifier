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

test('the catalogue holds the wording fixed by SP-002', () => {
  expect(messages.firstRun).toMatchObject({
    title: 'Bem-vindo ao Classificador Bancário',
    name: 'Nome da conta',
    nameHint: 'por exemplo, "Conta à ordem CGD"',
    submit: 'Criar conta',
    nameMissing: 'Indique um nome para a conta.',
    nameTaken: 'Já existe uma conta com esse nome.',
  });
  expect(messages.accounts.title).toBe('Contas');
  expect(messages.accounts.types.checking).toBe('Conta à ordem');
  expect(messages.errors.unexpected).toBe(
    'Não foi possível concluir a operação. Tente de novo; se o problema continuar, reinicie a aplicação.',
  );
});

test('the catalogue holds the wording fixed by SP-001', () => {
  expect(messages.product.name).toBe('Classificador Bancário');
  expect(messages.openFromStart.title).toBe(
    'Abra a aplicação a partir do endereço mostrado no arranque.',
  );
  expect(messages.notResponding.title).toBe('A aplicação deixou de responder — volte a iniciá-la.');
});
