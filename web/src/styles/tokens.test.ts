/// <reference types="vite/client" />
import { describe, expect, test } from 'vitest';
import TOKENS from './tokens.css?raw';

const SOURCES = import.meta.glob<string>(['/src/**/*.css', '/src/**/*.tsx', '!/src/**/*.test.tsx'], {
  query: '?raw',
  import: 'default',
  eager: true,
});

type Pair = { light: string; dark: string };
const colours = new Map<string, Pair>(
  [...TOKENS.matchAll(/--color-([\w-]+): light-dark\((#[0-9a-f]{6}), (#[0-9a-f]{6})\);/g)].map(
    ([, name, light, dark]) => [name!, { light: light!, dark: dark! }],
  ),
);

/** Relative luminance and contrast ratio, as WCAG 2.2 defines them. */
function luminance(hex: string) {
  const [red, green, blue] = [1, 3, 5].map((start) => {
    const value = parseInt(hex.slice(start, start + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}
function contrast(one: string, other: string) {
  const [dark, light] = [luminance(one), luminance(other)].sort((a, b) => a - b) as [number, number];
  return (light + 0.05) / (dark + 0.05);
}

const PAGE = ['background', 'surface', 'surface-sunken', 'surface-hover'];
const SOFT = ['primary-soft', 'success-soft', 'warning-soft', 'danger-soft'];
const on = (texts: string[], grounds: string[], least: number) =>
  texts.flatMap((text) => grounds.map((ground) => [text, ground, least] as const));

// The pairs the components use. The same list is in design-system.md.
const PAIRS = [
  ...on(['text'], [...PAGE, ...SOFT], 4.5),
  ...on(['text-muted', 'primary', 'primary-hover'], PAGE, 4.5),
  ...on(['money-in', 'money-out'], ['background', 'surface', 'surface-sunken'], 4.5),
  ...on(['danger'], ['background', 'surface', 'danger-soft'], 4.5),
  ...on(['on-primary'], ['primary', 'primary-hover', 'primary-active'], 4.5),
  ...on(['on-danger'], ['danger', 'danger-hover'], 4.5),
  ...on(['on-primary-soft'], ['primary-soft'], 4.5),
  ...on(['on-hero', 'on-hero-muted'], ['hero'], 4.5),
  // Icons, control boundaries, focus and chart marks
  ...on(['border-control'], ['background', 'surface', 'surface-sunken'], 3),
  ...on(['focus'], [...PAGE, ...SOFT], 3),
  ...on(['success'], ['success-soft', 'surface'], 3),
  ...on(['warning'], ['warning-soft', 'surface'], 3),
  ...on(['money-in'], ['money-in-soft'], 3),
  ...on(['text', 'text-muted'], ['money-out-soft'], 3),
  ...on(['chart-1', 'chart-2', 'chart-3'], ['surface'], 3),
];

describe.each(['light', 'dark'] as const)('contrast in the %s theme', (theme) => {
  test.each(PAIRS)('%s on %s is at least %s', (text, ground, least) => {
    const ratio = contrast(colours.get(text)![theme], colours.get(ground)![theme]);
    expect(ratio).toBeGreaterThanOrEqual(least);
  });
});

test('only the tokens file has raw colours, and every token used exists', () => {
  const defined = new Set([...TOKENS.matchAll(/^\s*(--[\w-]+):/gm)].map(([, name]) => name));
  const files = Object.entries(SOURCES).filter(([file]) => !file.endsWith('/tokens.css'));
  expect(files.length).toBeGreaterThan(5);
  for (const [file, text] of files) {
    expect(text, file).not.toMatch(/#[0-9a-f]{3,8}\b|\b(rgb|hsl|oklch)a?\(/i);
    for (const [, name] of text.matchAll(/var\((--[\w-]+)/g)) {
      if (!name!.startsWith('--message-')) {
        expect(defined, `${file} uses ${name}`).toContain(name);
      }
    }
  }
});
