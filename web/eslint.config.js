import jsxA11y from 'eslint-plugin-jsx-a11y';
import tseslint from 'typescript-eslint';

const AS_TEXT = 'Text from a statement file is shown as text, never as HTML.';
const IN_CATALOGUE = 'Text comes from the message catalogue (src/messages).';
const NOT_KEPT = 'Each start is a new address: the browser keeps nothing between runs.';

/** `object.name` and `object['name']`, for the names that match. */
const member = (names, object = '') =>
  `MemberExpression${object}:matches([property.name=/^(${names})$/], [property.value=/^(${names})$/])`;

const RAW_HTML_PROPERTIES = 'innerHTML|outerHTML|srcdoc';
const RAW_HTML_METHODS =
  'insertAdjacentHTML|setHTMLUnsafe|parseHTMLUnsafe|parseFromString|createContextualFragment';
const RAW_HTML_ATTRIBUTES = 'dangerouslySetInnerHTML|srcDoc|srcdoc';

const noRawHtml = [
  `JSXAttribute[name.name=/^(${RAW_HTML_ATTRIBUTES})$/]`,
  `Property:matches([key.name=/^(${RAW_HTML_ATTRIBUTES})$/], [key.value=/^(${RAW_HTML_ATTRIBUTES})$/])`,
  `AssignmentExpression > ${member(RAW_HTML_PROPERTIES)}.left`,
  member(RAW_HTML_METHODS),
  member('write|writeln', "[object.name='document']"),
  member('write|writeln', "[object.property.name='document']"),
].map((selector) => ({ selector, message: AS_TEXT }));

const noBrowserStorage = [
  member('cookie', "[object.name='document']"),
  member('cookie', "[object.property.name='document']"),
  member('serviceWorker'),
].map((selector) => ({ selector, message: NOT_KEPT }));

const TEXT_ATTRIBUTES = 'alt|title|placeholder|aria-label|aria-description';
const TEXT_PLACES = [
  ':matches(JSXElement, JSXFragment) > JSXExpressionContainer',
  `JSXAttribute[name.name=/^(${TEXT_ATTRIBUTES})$/] > JSXExpressionContainer`,
];
/** The text itself, or one side of a choice: `{open ? 'Fechar' : 'Abrir'}`. */
const TEXT_VALUES = ['>', '> :matches(ConditionalExpression, LogicalExpression, BinaryExpression) >'];

const noTextInComponents = [
  'JSXText[value=/\\S/]',
  `JSXAttribute[name.name=/^(${TEXT_ATTRIBUTES})$/] > Literal[value=/\\S/]`,
  ...TEXT_PLACES.flatMap((place) =>
    TEXT_VALUES.flatMap((value) => [
      `${place} ${value} Literal[value=/\\S/]`,
      // Joining two texts of the catalogue with a sign is allowed.
      `${place} ${value} TemplateLiteral > TemplateElement[value.raw=/\\p{L}/u]`,
    ]),
  ),
].map((selector) => ({ selector, message: IN_CATALOGUE }));

const FETCH = ['fetch', 'XMLHttpRequest'];
const STORAGE = ['localStorage', 'indexedDB', 'caches', 'sessionStorage'];

/** Refuses the names alone and through `window`, `globalThis` or `self`. */
const restrictGlobals = (names) => {
  const globals = names.map((name) => ({
    name,
    message: FETCH.includes(name) ? 'Call the API through src/api/client.ts.' : NOT_KEPT,
  }));
  return ['error', { globals, checkGlobalObject: true }];
};
/** `const { fetch } = window` and the like. */
const noTakenApart = (names) => ({
  selector:
    'VariableDeclarator[init.name=/^(window|globalThis|self)$/] > ObjectPattern > ' +
    `Property[key.name=/^(${names.join('|')})$/]`,
  message: 'Not allowed through the global object either.',
});

const restricted = (names, ...syntax) => ({
  'no-restricted-globals': restrictGlobals(names),
  'no-restricted-syntax': ['error', ...noRawHtml, ...noBrowserStorage, noTakenApart(names), ...syntax],
});

export default tseslint.config(
  { ignores: ['dist', 'coverage', 'playwright-report', 'test-results', 'src/api/schema.gen.ts'] },
  ...tseslint.configs.recommended,
  {
    files: ['src/**/*.{ts,tsx}'],
    ...jsxA11y.flatConfigs.recommended,
  },
  {
    files: ['src/**/*.{ts,tsx}'],
    // Known by name, so that `window.fetch` is seen as `fetch`.
    languageOptions: { globals: { window: 'readonly', globalThis: 'readonly', self: 'readonly' } },
    rules: restricted([...FETCH, ...STORAGE], ...noTextInComponents),
  },
  {
    // The only place that calls the API.
    files: ['src/api/client.ts'],
    rules: restricted(STORAGE, ...noTextInComponents),
  },
  {
    // The only place that stores something: the start-up token, for this tab.
    files: ['src/api/startup-token.ts'],
    rules: restricted(
      [...FETCH, ...STORAGE.filter((name) => name !== 'sessionStorage')],
      ...noTextInComponents,
    ),
  },
  {
    // Tests stand in for the network and look at what was stored, and their
    // invented texts are not texts of the product.
    files: ['src/**/*.test.{ts,tsx}'],
    rules: restricted(STORAGE.filter((name) => name !== 'sessionStorage')),
  },
);
