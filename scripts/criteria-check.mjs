// Every acceptance criterion of the stories has a test that names it, and no
// test names one that does not exist (SP-022, Behavior 5).
//
//   node scripts/criteria-check.mjs
//
// A test names a criterion at the start of its title or of the comment above
// it, `S-001/AC-4, AC-5 and SP-004/TC-2: ...`, or in the name of its function,
// `s001_ac4_...`. A list, `AC-4 and AC-5`, and a range, `AC-1 to AC-6`, are
// understood. What does not count: the heading of a file, a mention in the
// middle of a sentence, code of the product, a test that is skipped.
//
// That a test proves its criterion is not said here: somebody has to read it.
//
// First it proves itself on invented texts. Exit code: 0 when all is right.
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const STORIES = '.develop/stories';
/** Changed only by a decision about the stories: it is how a criterion that is
 * no longer read, or was taken out, is noticed. */
const EXPECTED = 86;
const SOURCES = ['backend', 'web', 'scripts'];
const NOT_SOURCES = ['node_modules', 'target', 'dist', 'coverage', 'test-results', 'playwright-report', 'data'];
/** Its own examples are not tests. */
const MYSELF = 'scripts/criteria-check.mjs';

// ---- what a text names ------------------------------------------------------------

const ANY = String.raw`(?:S-\d+\/AC|SP-\d+\/TC|AC|TC)-\d+`;
const JOINED = String.raw`(?:\s*,\s*and\s+|\s*,\s*|\s*;\s*|\s+and\s+|\s+to\s+)`;
const LEADING = new RegExp(String.raw`^\s*(${ANY}(?:${JOINED}${ANY})*)(?!\d)`);
/** Wherever it is, to find one that does not exist. */
const ANYWHERE = new RegExp(String.raw`S-\d+\/AC-\d+(?:${JOINED}AC-\d+)*(?!\d)`, 'g');

/** The criteria of `S-001/AC-1 to AC-3, AC-5 and SP-004/TC-2`. */
function criteriaIn(list) {
  const found = [];
  let story;
  let last;
  for (const [, joint, group, kind, digits] of list.matchAll(
    /(to\s+)?(?:(S-\d+|SP-\d+)\/)?(AC|TC)-(\d+)/g,
  )) {
    if (group) story = group;
    const number = Number(digits);
    if (kind === 'AC' && story?.startsWith('S-')) {
      const first = joint && !group && last < number ? last + 1 : number;
      for (let each = first; each <= number; each += 1) found.push(`${story}/AC-${each}`);
    }
    last = number;
  }
  return found;
}

const named = (text) => criteriaIn(LEADING.exec(text)?.[1] ?? '');

/** The comment that ends right above this line, without its signs. */
function commentAbove(lines, at) {
  const text = [];
  for (let line = at - 1; line >= 0; line -= 1) {
    const comment = /^\s*(?:\/\/\/?(?!!)|\/?\*+\/?)\s?(.*?)(?:\s*\*\/)?$/.exec(lines[line]);
    if (!comment) break;
    text.unshift(comment[1]);
  }
  return text.join(' ');
}

/** What the tests of a file name. */
function criteriaOfTests(file, text) {
  const lines = text.split('\n');
  const found = [];
  if (file.endsWith('.rs')) {
    // The attributes of a function, and the comments among them, go together.
    for (let at = 0; at < lines.length; at += 1) {
      if (!/^\s*#\[(tokio::)?test\b/.test(lines[at])) continue;
      let first = at;
      while (first > 0 && /^\s*(#\[|\/\/(?!!))/.test(lines[first - 1])) first -= 1;
      let name = at;
      while (name < lines.length && !/\bfn\s+\w+/.test(lines[name])) name += 1;
      const around = lines.slice(first, name);
      if (around.some((line) => /^\s*#\[ignore\b/.test(line))) continue;
      const comments = around.filter((line) => /^\s*\/\//.test(line)).map((line) => line.replace(/^\s*\/\/+\s?/, ''));
      found.push(...named(comments.join(' ')));
      const inName = /\bfn\s+s(\d{3})_ac(\d+)_/.exec(lines[name] ?? '');
      if (inName) found.push(`S-${inName[1]}/AC-${Number(inName[2])}`);
    }
    return found;
  }
  if (!/\.(test|spec)\.(ts|tsx|mjs)$/.test(file)) return found;
  // `test('…'`, `it('…'`, a `test` with fixtures, and the end of `test.each([…])('…'`.
  // Not `test.skip(` nor `test.fixme(`.
  const title = /^[ \t]*(?:(?:\w*[tT]est\w*|it)|[\])}, \t]*\))\(\s*(['"`])((?:\\.|(?!\1)[^\\])*)\1/gm;
  for (const match of text.matchAll(title)) {
    const at = text.slice(0, match.index).split('\n').length - 1;
    found.push(...named(match[2]), ...named(commentAbove(lines, at)));
  }
  return found;
}

// ---- the check --------------------------------------------------------------------

/**
 * `stories` and `sources` are lists of `[file, text]`. Returns the criteria,
 * each with the files whose tests name it, and what is wrong.
 */
function check(stories, sources, expected) {
  const criteria = new Map();
  const wrong = [];
  for (const [file, text] of stories) {
    const story = /S-\d+/.exec(path.basename(file))[0];
    for (const [, number] of text.matchAll(/^- \*\*AC-(\d+)\*\*/gm)) {
      const criterion = `${story}/AC-${number}`;
      if (criteria.has(criterion)) wrong.push(`${criterion} is twice in ${file}`);
      criteria.set(criterion, new Set());
    }
  }
  if (criteria.size !== expected) wrong.push(`the stories have ${criteria.size} criteria, and not ${expected}`);
  for (const [file, text] of sources) {
    for (const criterion of criteriaOfTests(file, text)) criteria.get(criterion)?.add(file);
    // Comments that go on in the next line are read as one.
    const joined = text.replace(/\n\s*\/\/[/!]?/g, ' ');
    const all = [...joined.matchAll(ANYWHERE)].flatMap(([list]) => criteriaIn(list));
    for (const criterion of new Set([...all, ...criteriaOfTests(file, text)])) {
      if (!criteria.has(criterion)) wrong.push(`${criterion} is named in ${file} and does not exist`);
    }
  }
  for (const [criterion, files] of criteria) {
    if (files.size === 0) wrong.push(`${criterion} has no test that names it`);
  }
  return { criteria, wrong };
}

// ---- the proof --------------------------------------------------------------------

const story = (number, count) => [
  `S-00${number}-x.md`,
  Array.from({ length: count }, (_, index) => `- **AC-${index + 1}** — Given`).join('\n'),
];
const rust = (above, name = 'works') => ['backend/a.rs', `${above}\n#[test]\nfn ${name}() {}\n`];
const web = (text) => ['web/a.spec.ts', text];
/** Invented stories with five and two criteria, what the tests say, and what is
 * wrong then: `all` needs no more, the others are what has to be said. */
const CASES = [
  ['a list and a range', [rust('// S-001/AC-1 to AC-3, AC-4 and AC-5'), rust('// S-002/AC-1, AC-2: x')], []],
  ['a title', [web("test('S-001/AC-1 to AC-5, SP-004/TC-7: x', () => {});\ntest('S-002/AC-1 and AC-2: x', f);")], []],
  ['another list first', [web("test('SP-001/TC-9, S-001/AC-1 to AC-5, S-002/AC-1, AC-2 x', f);")], []],
  ['a table of cases', [web("test.each([\n  1,\n])('S-001/AC-1 to AC-5, S-002/AC-1 to AC-2: %i', f);")], []],
  ['a comment above the test', [web("// S-001/AC-1 to AC-5,\n// S-002/AC-1 to AC-2: x\ntest('x', f);")], []],
  ['the name of a function', [rust('// S-001/AC-2 to AC-5', 's001_ac1_x'), rust('// S-002/AC-1 to AC-2')], []],
  ['attributes in between', [['backend/a.rs', '// S-001/AC-1 to AC-5, S-002/AC-1, AC-2\n#[cfg(unix)]\n#[tokio::test]\nasync fn x() {}']], []],
  ['one without a test', [rust('// S-001/AC-1 to AC-4'), rust('// S-002/AC-1, AC-2')], ['S-001/AC-5 has no test']],
  ['a gap in a list', [rust('// S-001/AC-1, AC-3 to AC-5'), rust('// S-002/AC-1, AC-2')], ['S-001/AC-2 has no test']],
  ['ten is not one', [rust('// S-001/AC-2 to AC-5'), rust('// S-002/AC-1, AC-2'), rust('// SP-001/TC-1, AC-1')], ['S-001/AC-1 has no test']],
  ['only the heading of a file', [['backend/a.rs', '//! S-001/AC-1 to AC-5\n\n// S-002/AC-1, AC-2\n#[test]\nfn x() {}']], [1, 2, 3, 4, 5].map((each) => `S-001/AC-${each} has no test`)],
  ['only code of the product', [rust('// S-001/AC-1 to AC-5'), ['web/a.ts', '// S-002/AC-1, AC-2\nconst test = 1;']], ['S-002/AC-1 has no test', 'S-002/AC-2 has no test']],
  ['in the middle of a sentence', [rust('// S-001/AC-1 to AC-5'), rust('// S-002/AC-1, as in S-002/AC-2')], ['S-002/AC-2 has no test']],
  ['a test that is skipped', [rust('// S-001/AC-1 to AC-5'), web("test.skip('S-002/AC-1 to AC-2: x', f);")], ['S-002/AC-1 has no test', 'S-002/AC-2 has no test']],
  ['a test that is ignored', [rust('// S-001/AC-1 to AC-5'), ['backend/b.rs', '// S-002/AC-1, AC-2\n#[test]\n#[ignore = "x"]\nfn x() {}']], ['S-002/AC-1 has no test', 'S-002/AC-2 has no test']],
  ['a story that does not exist', [rust('// S-001/AC-1 to AC-5'), rust('// S-002/AC-1, AC-2'), rust('// S-009/AC-1')], ['S-009/AC-1 is named in backend/a.rs']],
  ['a criterion that does not exist', [rust('// S-001/AC-1 to AC-6'), rust('// S-002/AC-1, AC-2')], ['S-001/AC-6 is named in backend/a.rs']],
  ['one that does not exist, in a heading', [rust('// S-001/AC-1 to AC-5'), rust('// S-002/AC-1, AC-2'), ['backend/b.rs', '//! see S-002/AC-1 and\n//! AC-3']], ['S-002/AC-3 is named in backend/b.rs']],
  ['one that does not exist, in a function', [rust('// S-001/AC-1 to AC-5'), rust('// S-002/AC-1, AC-2', 's002_ac12_x')], ['S-002/AC-12 is named in backend/a.rs']],
];
let failed = 0;
for (const [name, sources, expected] of CASES) {
  const { wrong } = check([story(1, 5), story(2, 2)], sources, 7);
  if (wrong.length === expected.length && expected.every((words, index) => wrong.some((why) => why.startsWith(words) && index >= 0))) continue;
  failed += 1;
  console.log(`  FAIL  the check itself, ${name}: ${wrong.join('; ') || 'nothing was wrong'}`);
}
if (check([story(1, 5)], [rust('// S-001/AC-1 to AC-5')], 7).wrong.length !== 1) {
  failed += 1;
  console.log('  FAIL  the check itself: criteria that are gone were not noticed');
}

// ---- the real files -----------------------------------------------------------------

const read = (file) => [file, readFileSync(path.join(ROOT, file), 'utf8')];
function* filesIn(folder) {
  for (const entry of readdirSync(path.join(ROOT, folder), { withFileTypes: true })) {
    const file = `${folder}/${entry.name}`;
    if (entry.isDirectory()) {
      if (!NOT_SOURCES.includes(entry.name)) yield* filesIn(file);
    } else if (/\.(rs|ts|tsx|mjs)$/.test(entry.name) && file !== MYSELF) yield file;
  }
}
const stories = readdirSync(path.join(ROOT, STORIES)).filter((name) => /^S-\d+-.*\.md$/.test(name));
const sources = SOURCES.flatMap((folder) => [...filesIn(folder)]);
const { criteria, wrong } = check(
  stories.sort().map((name) => read(`${STORIES}/${name}`)),
  sources.map(read),
  EXPECTED,
);
for (const [criterion, files] of criteria) console.log(`${criterion.padEnd(12)} ${[...files].join(', ') || '-'}`);
wrong.forEach((why) => console.log(`  FAIL  ${why}`));
const tested = [...criteria.values()].filter((files) => files.size > 0).length;
console.log(
  `criteria-check: ${tested} of ${criteria.size} criteria have a test that names them; ` +
    `${CASES.length + 1 - failed} of ${CASES.length + 1} cases of the check itself passed`,
);
process.exit(failed === 0 && wrong.length === 0 ? 0 : 1);
