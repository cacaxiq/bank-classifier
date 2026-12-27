// Proves that the hosted workflow keeps to what was approved (SP-017/TC-7,
// ADR 0018, security of cycle 07), and that each rule refuses what it is for.
//
//   node scripts/workflow-test.mjs
//
// The rules say what is allowed, never what is forbidden: a trigger, a key, an
// action or an expression nobody thought of is refused, and each job has to be
// exactly the one that was read (C20): a suite cannot be lost unnoticed. So is any form of YAML
// that this file does not read, instead of being guessed.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const FOLDER = fileURLToPath(new URL('../.github/workflows/', import.meta.url));
const ACTIONS = ['actions/checkout', 'actions/upload-artifact', 'actions/download-artifact'];
const MACHINES = ['windows-2025', 'macos-15', 'macos-15-intel', 'ubuntu-24.04'];
const FINAL = ['Classificador-Bancario-Mac.zip', 'Classificador-Bancario.exe'];
const UNTESTED = /^por-testar-(windows|mac|\$\{\{ matrix\.system \}\})$/;
const ONLY_READ = JSON.stringify({ contents: 'read' });
/** Values that nobody outside can choose. No event, branch name or token. */
const EXPRESSION =
  /^(!cancelled\(\)|always\(\)|matrix\.(system|machine)|steps\.\w+\.(outcome|outputs\.\w+)|needs\.build\.outputs\.\w+|github\.ref|'[\w./-]*'|&&|==|\s)+$/;

/**
 * What each job is, exactly: its machines, and its steps in their order. After
 * each, the fingerprint of the whole step (script, condition, values), and of
 * the job without its steps. Any change is refused until it was read and its
 * new fingerprint, which the refusal gives, is written here with it.
 */
const APPROVED = {
  build: [
    'machines: windows-2025, macos-15',
    'the job 8e00d30a2aab737a',
    'Keep the line endings of the repository 58f64560c78d69cd',
    'actions/checkout 8957e1c08310d968',
    'Install pnpm, with the hash of web/package.json fd0fba941e23408c',
    'Version and tools 3bf19f0bed496752',
    'Build the interface a165d50c945eafa2',
    'Build the program for Windows 235c9d814283088a',
    'Build the program for the Mac, for both processors 65722b2dc1a0eb18',
    'SHA-256 of the file 4cafd31e60321c2f',
    'actions/upload-artifact 87d5b4ef23ac3832',
  ],
  test: [
    'machines: windows-2025, macos-15, macos-15-intel',
    'the job 1be2d5ba74c7d5af',
    'Keep the line endings of the repository 58f64560c78d69cd',
    'actions/checkout 8957e1c08310d968',
    'Install pnpm, with the hash of web/package.json fd0fba941e23408c',
    'actions/download-artifact cd173a9ffbce3026',
    'Check that it is the file that was built, and unpack it 6153187e3d5e097e',
    'Build the interface e86e620035daf4b3',
    'Rust suite 12a7827446d2da9e',
    'Interface suite 50f0937696b6da36',
    'Install the browser engines of this machine e23387bfc8a33510',
    'End-to-end suite on the file, in Chromium 2a9a6287922cd8b3',
    'End-to-end suite on the file, in Firefox 15aec855bcf5e36e',
    'End-to-end suite on the file, in WebKit 5806c64551dd5e4e',
    'Journeys and limits on the file, measured f401f0cde4756a71',
    'The file opened as a person opens it 05fba50e91625005',
    'What passed on this machine 460c6cd22c6f6686',
  ],
  deliver: [
    'machines: ubuntu-24.04',
    'the job d0048b433bf1dc6b',
    'actions/download-artifact 4ed3129b5703bb86',
    'actions/download-artifact 2ac9fd5f6395dd10',
    'Compare with the build, and give the names b2b2c3448a0c87d7',
    'actions/upload-artifact e648914b93bcfddc',
    'actions/upload-artifact 06e585f51c896c5a',
  ],
};
const fingerprint = (value) => createHash('sha256').update(JSON.stringify(value)).digest('hex').slice(0, 16);
const shape = ({ steps = [], ...job }, machines) => [
  `machines: ${machines.join(', ')}`,
  `the job ${fingerprint(job)}`,
  ...steps.map((step) => `${step.name ?? String(step.uses).split('@')[0]} ${fingerprint(step)}`),
];

/** Letters of Portuguese and what a keyboard writes. No other end of a line, no
 * character that is not seen: readers of YAML do not agree about them. */
const INVISIBLE = /[^\n\x20-\x7e\u00a1-\u00ac\u00ae-\u017f]/;

// ---- the part of YAML that is used ------------------------------------------------

function parse(text) {
  const lines = text.split('\n').map((raw, index) => ({ raw, number: index + 1, indent: raw.search(/\S/) }));
  const stop = (line, why) => {
    throw new Error(`line ${line.number}: ${why}`);
  };
  let at = 0;
  const skipEmpty = () => {
    while (at < lines.length && (lines[at].indent < 0 || lines[at].raw[lines[at].indent] === '#')) at += 1;
  };

  const scalar = (source, line) => {
    const quoted = /^'((?:[^']|'')*)'\s*(?:#.*)?$/.exec(source);
    if (quoted) return quoted[1].replaceAll("''", "'");
    const plain = source.replace(/\s+#.*$/, '').trim();
    if (/^\[.*\]$/.test(plain)) return plain.slice(1, -1).split(',').map((item) => scalar(item.trim(), line));
    if (/^[&*!|>%@`"{[\]},?]/.test(plain) || /:(\s|$)/.test(plain)) stop(line, 'a form of YAML that is not read here');
    return plain;
  };

  const block = (indent) => {
    const kept = [];
    for (; at < lines.length && (lines[at].indent < 0 || lines[at].indent > indent); at += 1) kept.push(lines[at].raw);
    const first = Math.min(...kept.filter((line) => line.trim()).map((line) => line.search(/\S/)));
    return kept.map((line) => line.slice(first)).join('\n').trimEnd();
  };

  const node = (indent) => {
    skipEmpty();
    if (lines[at].raw.slice(indent).startsWith('- ')) {
      const items = [];
      for (skipEmpty(); at < lines.length && lines[at].indent === indent; skipEmpty()) {
        const line = lines[at];
        const item = line.raw.slice(indent);
        if (!item.startsWith('- ')) stop(line, 'expected an item of the list');
        const content = item.slice(2);
        if (/^[\w-]+:(\s|$)/.test(content)) {
          line.raw = `${' '.repeat(indent + 2)}${content}`;
          line.indent = indent + 2;
          items.push(node(indent + 2));
        } else {
          at += 1;
          items.push(scalar(content, line));
        }
      }
      return items;
    }
    const map = {};
    for (skipEmpty(); at < lines.length && lines[at].indent === indent; skipEmpty()) {
      const line = lines[at];
      const found = /^([A-Za-z_][\w-]*):(?:\s+(.*))?$/.exec(line.raw.slice(indent));
      if (!found) stop(line, 'a form of YAML that is not read here');
      const [, key, value = ''] = found;
      if (Object.hasOwn(map, key)) stop(line, `"${key}" twice`);
      at += 1;
      if (value === '|') map[key] = block(indent);
      else if (value !== '' && !value.startsWith('#')) map[key] = scalar(value, line);
      else {
        skipEmpty();
        const isInside = at < lines.length && lines[at].indent > indent;
        map[key] = isInside ? node(lines[at].indent) : null;
      }
    }
    if (at < lines.length && lines[at].indent > indent) stop(lines[at], 'more to the right than what is before it');
    return map;
  };

  const tab = lines.find(({ raw }) => raw.includes('\t') || raw.includes('\r'));
  if (tab) stop(tab, 'a tab or a carriage return');
  const whole = node(0);
  skipEmpty();
  if (at < lines.length) stop(lines[at], 'what is left was not read');
  return whole;
}

// ---- the rules --------------------------------------------------------------------

/** Everything that is wrong with the text of the workflow. */
export function problems(text) {
  const wrong = [];
  const need = (condition, why) => condition || wrong.push(why);
  const onlyKeys = (map, keys, where) => {
    for (const key of Object.keys(map ?? {})) need(keys.includes(key), `${where}: "${key}" is not allowed`);
  };
  const sign = INVISIBLE.exec(text)?.[0];
  need(!sign, `an invisible or unknown character: U+${sign?.codePointAt(0).toString(16).padStart(4, '0')}`);
  let workflow;
  try {
    workflow = parse(text);
  } catch (error) {
    return [...wrong, error.message];
  }

  onlyKeys(workflow, ['name', 'on', 'permissions', 'concurrency', 'defaults', 'jobs'], 'the workflow');
  const { on, permissions, jobs = {} } = workflow;
  const triggers = on && typeof on === 'object' && !Array.isArray(on) ? on : { [`${on}`]: null };
  onlyKeys(triggers, ['push', 'workflow_dispatch'], 'on');
  onlyKeys(triggers.push, ['branches', 'paths'], 'on.push');
  need(JSON.stringify(triggers.push?.branches) === '["main"]', 'on.push: only the branch main');
  need(triggers.push?.paths?.length > 0, 'on.push: records alone must not start a run');
  need(triggers.workflow_dispatch == null, 'on.workflow_dispatch: takes no input');
  need(JSON.stringify(permissions) === ONLY_READ, 'permissions: only `contents: read`');
  need(JSON.stringify(workflow.defaults) === '{"run":{"shell":"bash"}}', 'defaults: only the shell');

  const finals = [];
  for (const [name, job] of Object.entries(jobs)) {
    onlyKeys(
      job,
      ['name', 'needs', 'if', 'runs-on', 'timeout-minutes', 'strategy', 'outputs', 'permissions', 'steps'],
      name,
    );
    need(!('permissions' in job) || JSON.stringify(job.permissions) === ONLY_READ, `${name}: more permissions`);
    need(Number(job['timeout-minutes']) > 0, `${name}: no time limit`);
    onlyKeys(job.strategy, ['fail-fast', 'matrix'], `${name}.strategy`);
    onlyKeys(job.strategy?.matrix, ['include'], `${name}.strategy.matrix`);
    const fromMatrix = job['runs-on'] === '${{ matrix.machine }}';
    const machines = fromMatrix ? (job.strategy?.matrix?.include ?? []).map(({ machine }) => machine) : [job['runs-on']];
    need(machines.length > 0 && machines.every((machine) => MACHINES.includes(machine)), `${name}: another machine`);

    const [approved, found] = [APPROVED[name] ?? [], shape(job, machines)];
    const missing = approved.filter((line) => !found.includes(line));
    const added = found.filter((line) => !approved.includes(line));
    const isSame = JSON.stringify(approved) === JSON.stringify(found);
    need(isSame, `${name}: not the approved job; without: ${missing.join(' | ')}; with: ${added.join(' | ')}`);

    let isCompared = false;
    for (const step of job.steps ?? []) {
      onlyKeys(step, ['name', 'id', 'if', 'timeout-minutes', 'uses', 'with', 'run', 'env'], name);
      need(Boolean(step.uses) !== Boolean(step.run), `${name}: a step either runs or uses`);
      if (step.run) {
        need(!step.run.includes('${{'), `${name}: a value of GitHub inside a script; pass it by env`);
        isCompared ||= /^printf .*"\$WINDOWS_SHA256".*"\$MAC_SHA256".*\| sha256sum --check --strict$/m.test(step.run);
        continue;
      }
      const [action, commit] = String(step.uses).split('@');
      need(ACTIONS.includes(action), `${name}: ${action} is not an approved action`);
      need(/^[0-9a-f]{40}$/.test(commit ?? ''), `${name}: ${action} is not named by its commit`);
      const given = step.with ?? {};
      if (action === 'actions/checkout') {
        onlyKeys(given, ['persist-credentials'], `${name}: ${action}`);
        need(given['persist-credentials'] === 'false', `${name}: the check-out keeps the credentials`);
      } else if (action === 'actions/download-artifact') {
        onlyKeys(given, ['name', 'path'], `${name}: ${action}`);
        need(UNTESTED.test(given.name), `${name}: downloads something else`);
      } else if (action === 'actions/upload-artifact') {
        onlyKeys(
          given,
          ['name', 'path', 'archive', 'retention-days', 'if-no-files-found', 'overwrite'],
          `${name}: ${action}`,
        );
        if (FINAL.includes(given.path)) {
          finals.push(given.path);
          need(!('name' in given) && given.archive === 'false', `${name}: the file is not offered as it is`);
          need(given['retention-days'] === '90', `${name}: the file is not kept 90 days`);
          need(isCompared, `${name}: a file has its name before it was compared with the build`);
          need(job.if === "github.ref == 'refs/heads/main'", `${name}: offers a file of another branch`);
          need(!('if' in step), `${name}: offers a file under a condition`);
          const others = Object.keys(jobs).filter((other) => other !== name);
          need(JSON.stringify([job.needs].flat().sort()) === JSON.stringify(others.sort()), `${name}: does not wait for every job`);
        } else {
          need(UNTESTED.test(given.name), `${name}: uploads something else`);
          need(given.path === 'por-testar/por-testar.*', `${name}: uploads more than the untested file`);
          need(given['retention-days'] === '1', `${name}: the untested file is kept more than a day`);
        }
      }
    }
  }
  need(Object.keys(APPROVED).every((name) => name in jobs), 'not the approved jobs: one is missing');
  need(JSON.stringify(finals.sort()) === JSON.stringify(FINAL), 'the two files are not offered once each');

  const visit = (value, where) => {
    if (value && typeof value === 'object') {
      for (const [key, inside] of Object.entries(value)) visit(inside, `${where}.${key}`);
      return;
    }
    const texts = [...String(value).matchAll(/\$\{\{(.*?)\}\}/gs)].map(([, inside]) => inside);
    // An `if` is an expression without the marks too.
    if (where.endsWith('.if') && texts.length === 0) texts.push(String(value));
    for (const inside of texts) need(EXPRESSION.test(inside), `${where}: \`${inside.trim()}\` is not an approved value`);
  };
  visit(workflow, 'workflow');
  return wrong;
}

// ---- the proof ----------------------------------------------------------------------

const file = 'program.yml';
const original = readFileSync(path.join(FOLDER, file), 'utf8');
let failed = 0;
let passed = 0;
const result = (isRight, name, details = []) => {
  if (isRight) passed += 1;
  else {
    failed += 1;
    console.log(`  FAIL  ${name}`);
    details.forEach((detail) => console.log(`          ${detail}`));
  }
};

const others = readdirSync(FOLDER).filter((name) => name !== file);
result(others.length === 0, 'no other workflow', others);
result(problems(original).length === 0, `${file} keeps to the rules`, problems(original));

const CHECKOUT = 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1';
const STEPS = '    steps:\n';
/** What is wrong, how it is made, and the word the refusal has to have. */
const CASES = [
  ['pull_request', ['  workflow_dispatch:\n', '  workflow_dispatch:\n  pull_request:\n'], 'pull_request'],
  ['pull_request_target', ['  workflow_dispatch:\n', '  pull_request_target:\n'], 'pull_request_target'],
  ['workflow_run', ['  workflow_dispatch:\n', '  workflow_run:\n'], 'workflow_run'],
  ['issue_comment', ['  workflow_dispatch:\n', '  issue_comment:\n'], 'issue_comment'],
  ['a schedule', ['  workflow_dispatch:\n', '  schedule:\n    - cron: 1 1 1 1 1\n'], 'schedule'],
  ['triggers as a list', [/^on:\n[\s\S]*?\n\n/m, 'on: [push, pull_request]\n\n'], 'not allowed'],
  ['another branch', ['branches: [main]', 'branches: [main, x]'], 'branch main'],
  ['every branch', ['    branches: [main]\n', ''], 'branch main'],
  ['every tag', ['    branches: [main]\n', '    branches: [main]\n    tags: [v1]\n'], 'tags'],
  ['every path', [/ {4}paths:\n( {6}- .*\n)+/, ''], 'records'],
  ['an input', ['  workflow_dispatch:\n', '  workflow_dispatch:\n    inputs:\n      x: y\n'], 'input'],
  ['permission to write', ['contents: read', 'contents: write'], 'permissions'],
  ['another permission', ['  contents: read\n', '  contents: read\n  actions: read\n'], 'permissions'],
  ['all permissions', ['permissions:\n  contents: read\n', 'permissions: write-all\n'], 'permissions'],
  ['no permissions stated', ['permissions:\n  contents: read\n', ''], 'permissions'],
  ['permission in a job', [STEPS, `    permissions:\n      contents: write\n${STEPS}`], 'more permissions'],
  ['an action by its tag', [CHECKOUT, 'actions/checkout@v7'], 'by its commit'],
  ['an action by a short commit', [CHECKOUT, CHECKOUT.slice(0, -1)], 'by its commit'],
  ['another action', [CHECKOUT, CHECKOUT.replace('checkout', 'cache')], 'approved action'],
  ['an action of others', [CHECKOUT, CHECKOUT.replace('actions/', 'someone/')], 'approved action'],
  ['a reusable workflow', [STEPS, `    uses: someone/x/.github/workflows/y.yml@main\n${STEPS}`], '"uses"'],
  ['a container', [STEPS, `    container: someone/x\n${STEPS}`], '"container"'],
  ['credentials kept', ['persist-credentials: false', 'persist-credentials: true'], 'credentials'],
  ['another repository', ['persist-credentials: false', 'persist-credentials: false\n          repository: a/b'], '"repository"'],
  ['a secret', ['SYSTEM: ${{ matrix.system }}', 'SYSTEM: ${{ secrets.X }}'], 'secrets.X'],
  ['the token of the run', ['SYSTEM: ${{ matrix.system }}', 'SYSTEM: ${{ github.token }}'], 'github.token'],
  ['all of a context', ['SYSTEM: ${{ matrix.system }}', 'SYSTEM: ${{ toJSON(github) }}'], 'toJSON'],
  ['a text of an event', ['SYSTEM: ${{ matrix.system }}', 'SYSTEM: ${{ github.event.head_commit.message }}'], 'github.event'],
  ['a value inside a script', ['pnpm --dir web build', 'echo ${{ matrix.system }}'], 'inside a script'],
  ['the name of a branch in a script', ['pnpm --dir web build', 'echo ${{ github.ref_name }}'], 'inside a script'],
  ['the newest machine', ['machine: windows-2025', 'machine: windows-latest'], 'another machine'],
  ['a machine of somebody', ['runs-on: ubuntu-24.04', 'runs-on: self-hosted'], 'another machine'],
  ['no time limit', ['    timeout-minutes: 54\n', ''], 'time limit'],
  ['a failure that does not count', ['        id: rust\n', '        id: rust\n        continue-on-error: true\n'], 'continue-on-error'],
  ['a report uploaded', ['path: por-testar/por-testar.*', 'path: web/test-results'], 'more than the untested'],
  ['another name', ['name: por-testar-${{ matrix.system }}\n          path: por-testar/', 'name: x\n          path: por-testar/'], 'something else'],
  ['the untested file kept', ['retention-days: 1\n', 'retention-days: 90\n'], 'more than a day'],
  ['the name before the tests', ['path: por-testar/por-testar.*', 'path: Classificador-Bancario.exe'], 'before it was compared'],
  ['a file in a zip', ['archive: false', 'archive: true'], 'as it is'],
  ['one file missing', ['path: Classificador-Bancario-Mac.zip', 'path: README.md'], 'once each'],
  ['not waiting for the tests', ['needs: [build, test]', 'needs: build'], 'wait for every job'],
  ['a file after a failure', ["if: github.ref == 'refs/heads/main'", 'if: always()'], 'another branch'],
  ['a file of another branch', ["    if: github.ref == 'refs/heads/main'\n", ''], 'another branch'],
  ['no comparison', ['| sha256sum --check --strict', '| cat'], 'compared with the build'],
  ['the Rust suite removed', [/ {6}- name: Rust suite\n( {8}.*\n)+/, ''], 'not the approved'],
  ['the end-to-end suite removed', [/ {6}- name: End-to-end[^\n]*\n( {8}.*\n)+/, ''], 'not the approved'],
  ['the measured suite removed', [/ {6}- name: Journeys and limits[^\n]*\n( {8}.*\n)+/, ''], 'not the approved'],
  ['a measure that cannot fail', ['tee "$output" || result=$?', 'tee "$output" || true'], 'not the approved'],
  ['a target not met that passes', ["grep -v -E '^MEASURED( [|] [^|]+){3} [|] met$'", "grep -v -E '^MEASURED'"], 'not the approved'],
  ['a summary without the measured suite', ['            echo "| Journeys and limits, measured | $MEASURED |"\n', ''], 'not the approved'],
  ['a suite with no time of its own', ['        timeout-minutes: 15\n', ''], 'not the approved'],
  ['WebKit left out on the Macs', ["matrix.system == 'mac' }}\n        timeout", "matrix.system == 'x' }}\n        timeout"], 'not the approved'],
  ['a token not hidden', ["s/[0-9a-f]{64}/***/g' | tee \"$RUNNER_TEMP/e2e", "s/x/x/g' | tee \"$RUNNER_TEMP/e2e"], 'not the approved'],
  ['the list of finished tests lost', ["        if: always()\n", "        if: ${{ !cancelled() }}\n"], 'not the approved'],
  ['a file offered whatever happened', ["if: github.ref == 'refs/heads/main'", "if: always() && github.ref == 'refs/heads/main'"], 'another branch'],
  ['more time than an hour', ['timeout-minutes: 54', 'timeout-minutes: 90'], 'not the approved'],
  ['a machine removed', ['          - machine: macos-15-intel\n            system: mac\n', ''], 'not the approved'],
  ['a machine twice', ['machine: macos-15-intel', 'machine: macos-15'], 'not the approved'],
  ['a suite that cannot fail', ['--no-fail-fast 2>&1 |', '--no-fail-fast 2>&1 || true |'], 'not the approved'],
  ['a failure lost in a pipe', ['          case $SYSTEM in windows) end=', '          set +o pipefail\n          case $SYSTEM in windows) end='], 'not the approved'],
  ['a check that never runs', ["id: opened\n        if: ${{ !cancelled() && steps.ready.outcome == 'success' }}", "id: opened\n        if: ${{ !cancelled() && steps.ready.outcome == 'x' }}"], 'not the approved'],
  ['pnpm not compared', ['test "$found" = "$hash" ||', 'true ||'], 'not the approved'],
  ['another file after the comparison', ['mv windows/por-testar.exe Classificador-Bancario.exe', 'cp other Classificador-Bancario.exe'], 'not the approved'],
  ['one engine less on the Macs', ["*) engines='chromium firefox webkit'", "*) engines='chromium firefox'"], 'not the approved'],
  ['one engine less on Windows', ["windows) engines='chromium firefox'", "windows) engines='chromium'"], 'not the approved'],
  ['an engine installed and not used', ['BANK_CLASSIFIER_E2E_ENGINES: webkit', 'BANK_CLASSIFIER_E2E_ENGINES: chromium'], 'not the approved'],
  ['a result that says another thing', ['mac_sha256: ${{ steps.result.outputs.mac_sha256 }}', 'mac_sha256: ${{ steps.result.outputs.windows_sha256 }}'], 'not the approved'],
  ...['\u0085', '\u2028', '\u2029', '\u200b', '\u202e', '\ufeff', '\u00a0', '\u00ad'].map((sign) => [
    `the invisible character U+${sign.codePointAt(0).toString(16).padStart(4, '0')}`,
    ['name: program\n', `name: program # ${sign}\n`],
    'invisible',
  ]),
  ['a key twice', ['permissions:\n  contents: read\n', 'permissions:\n  contents: read\npermissions:\n  contents: write\n'], 'twice'],
  ['a quoted key', ['permissions:\n', '"permissions":\n'], 'not read here'],
  ['an anchor', ['permissions:\n', 'permissions: &x\n'], 'not read here'],
  ['a map in one line', ['permissions:\n  contents: read\n', 'permissions: { contents: write }\n'], 'not read here'],
];
for (const [name, [from, to], word] of CASES) {
  const changed = original.replace(from, () => to);
  const found = problems(changed);
  if (changed === original) result(false, `${name}: the case no longer changes the workflow`);
  else result(found.some((why) => why.includes(word)), `${name} is refused`, found);
}

// C21: the check of the file never reaches the data of a person. The program it
// names does not exist, so nothing could start even without the refusal.
const CHECK = fileURLToPath(new URL('./check-program.mjs', import.meta.url));
const clean = Object.fromEntries(
  Object.entries(process.env).filter(([name]) => !/^(CI|GITHUB_|BANK_CLASSIFIER_)/i.test(name)),
);
for (const [name, settings, word] of [
  ['without GitHub Actions', { CI: 'true' }, 'only on a machine of GitHub Actions'],
  ['with another value', { CI: 'true', GITHUB_ACTIONS: '1' }, 'only on a machine of GitHub Actions'],
  ...['BANK_CLASSIFIER_DATA_DIR', 'BANK_CLASSIFIER_PORT', 'bank_classifier_data_dir'].map((setting) => [
    `with ${setting}`,
    { CI: 'true', GITHUB_ACTIONS: 'true', [setting]: '/somewhere' },
    `${setting} is set`,
  ]),
  ['with none of them it goes on', { CI: 'true', GITHUB_ACTIONS: 'true' }, 'the program of the Rust suite is missing'],
]) {
  const { status, stdout } = spawnSync(process.execPath, [CHECK, 'no-file', 'v', 'no-such-program'], {
    env: { ...clean, ...settings },
    encoding: 'utf8',
  });
  result(status === 1 && stdout.includes(word), `check-program ${name}`, [stdout.trim()]);
}

console.log(`workflow-test: ${passed} passed, ${failed} failed`);
process.exit(failed === 0 ? 0 : 1);
