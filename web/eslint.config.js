import jsxA11y from 'eslint-plugin-jsx-a11y';
import tseslint from 'typescript-eslint';

const noRawHtml = [
  {
    selector: "JSXAttribute[name.name='dangerouslySetInnerHTML']",
    message: 'Text from a statement file is shown as text, never as HTML.',
  },
  {
    selector: "Property[key.name='dangerouslySetInnerHTML'], Property[key.value='dangerouslySetInnerHTML']",
    message: 'Text from a statement file is shown as text, never as HTML.',
  },
  {
    selector: "AssignmentExpression[left.property.name=/^(inner|outer)HTML$/]",
    message: 'Text from a statement file is shown as text, never as HTML.',
  },
];

const noTextInComponents = [
  {
    selector: 'JSXText[value=/\\S/]',
    message: 'Text comes from the message catalogue (src/messages).',
  },
  {
    selector: "JSXAttribute[name.name=/^(alt|title|placeholder|aria-label|aria-description)$/] > Literal",
    message: 'Text comes from the message catalogue (src/messages).',
  },
];

export default tseslint.config(
  { ignores: ['dist', 'coverage', 'playwright-report', 'test-results', 'src/api/schema.gen.ts'] },
  ...tseslint.configs.recommended,
  {
    files: ['src/**/*.{ts,tsx}'],
    ...jsxA11y.flatConfigs.recommended,
  },
  {
    files: ['src/**/*.{ts,tsx}'],
    rules: {
      'no-restricted-syntax': ['error', ...noRawHtml, ...noTextInComponents],
      'no-restricted-globals': [
        'error',
        { name: 'fetch', message: 'Call the API through src/api/client.ts.' },
        { name: 'localStorage', message: 'Only the start-up token is stored, in session storage.' },
      ],
    },
  },
  {
    files: ['src/api/client.ts'],
    rules: { 'no-restricted-globals': 'off' },
  },
);
