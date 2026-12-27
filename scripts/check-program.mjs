// Checks the file that is delivered on a machine of GitHub Actions, opened as a
// person opens it: SP-017/TC-3, TC-4 and TC-8 to TC-10, and Behaviors 2 and 9.
//
//   node scripts/check-program.mjs <file> <version> <other program>
//
// <file> is the Windows program, or the zip of the Mac; <other program> is one
// built with another version, which makes the data the new file has to find.
//
// It uses the default data folder of the account, so it runs only in GitHub
// Actions, with no setting of the program (`BANK_CLASSIFIER_*`) and when that
// folder does not exist yet. Anywhere else it refuses.
//
// The log of a run is public. Nothing here prints what the window shows, a
// session file or the address of the page, not even when a check fails: a
// message says what was expected. `say` hides a token and an address besides.
//
// Exit code: 0 when no check failed. What the machine does not allow is "NOT
// VERIFIED": it does not fail the run, and is in its summary.
import { execFileSync, spawn } from 'node:child_process';
import * as fs from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { defaultDataDir, removeDataDir } from '../web/e2e/harness.mjs';
import { bankExport } from '../web/e2e/statement.mjs';

const PAGE_LIMIT = 60_000;
const START_LIMIT = 30_000;
/** More than the program gives itself (SP-002 1b, SP-017 Behavior 6). */
const STOP_LIMIT = 9_000;
const SESSION_FILES = ['session.address', 'session.token', 'session.html', 'session.version'];
const ENTER = 'Prima Enter para fechar esta janela.';

// ---- what is said -------------------------------------------------------------

const hidden = (text) =>
  String(text)
    .replace(/[0-9a-f]{64}/gi, '***')
    .replace(/127\.0\.0\.1:\d+/g, '127.0.0.1:***');
const say = (text) => console.log(hidden(text));

class Failure extends Error {}
class NotVerified extends Error {}

const results = [];
function record(state, name, note = '') {
  results.push({ state, name, note });
  say(`${state.padEnd(12)}  ${name}${note ? `: ${note}` : ''}`);
}

/** Runs one check. Returns whether it passed. */
async function check(name, action) {
  try {
    record('PASS', name, (await action()) ?? '');
    return true;
  } catch (error) {
    const known = error instanceof Failure || error instanceof NotVerified;
    const why = known ? error.message : `the check itself broke: ${error.message} ${error.stack?.split('\n')[1]?.trim()}`;
    record(error instanceof NotVerified ? 'NOT VERIFIED' : 'FAIL', name, why);
    return false;
  }
}

function expect(condition, message) {
  if (!condition) throw new Failure(message);
}

const pause = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds));

/** The first true value of `find`, or undefined when the time passes. */
async function until(limit, find) {
  const end = Date.now() + limit;
  for (;;) {
    const found = await find();
    if (found) return found;
    if (Date.now() > end) return undefined;
    await pause(200);
  }
}

const run = (command, args, options = {}) =>
  execFileSync(command, args, { encoding: 'utf8', timeout: 60_000, stdio: ['ignore', 'pipe', 'pipe'], ...options });

/** Starts a command of the system and does not wait for it, as the program does. */
function launch(command, args, env = process.env) {
  const child = spawn(command, args, { env, stdio: 'ignore' });
  child.on('error', () => say(`the command did not start: ${path.basename(command)}`));
}

// ---- the two systems ----------------------------------------------------------

/**
 * What node cannot do with the window of another program. The text of the
 * window goes to a file, never to the output.
 */
const WINDOWS_HELPER = String.raw`
param([string]$Action, [string]$Target, [string]$Output)
$ErrorActionPreference = 'Stop'
if ($Action -eq 'open') { Start-Process -FilePath $Target; exit 0 }
if ($Action -eq 'access') { [IO.File]::WriteAllText($Output, (Get-Acl -LiteralPath $Target).Sddl); exit 0 }
if ($Action -eq 'me') {
  [IO.File]::WriteAllText($Output, [Security.Principal.WindowsIdentity]::GetCurrent().User.Value); exit 0
}
Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
public static class ProgramWindow {
  [StructLayout(LayoutKind.Sequential)] struct Coord { public short X; public short Y; }
  [StructLayout(LayoutKind.Sequential)] struct Info {
    public Coord Size; public Coord Cursor; public short Attributes;
    public short Left; public short Top; public short Right; public short Bottom; public Coord Largest;
  }
  [StructLayout(LayoutKind.Explicit, Size = 20)] struct Key {
    [FieldOffset(0)] public ushort Type; [FieldOffset(4)] public int Down; [FieldOffset(8)] public ushort Repeat;
    [FieldOffset(10)] public ushort Code; [FieldOffset(12)] public ushort Scan; [FieldOffset(14)] public ushort Text;
    [FieldOffset(16)] public uint State;
  }
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool FreeConsole();
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool AttachConsole(uint process);
  [DllImport("kernel32.dll")] static extern IntPtr GetConsoleWindow();
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
  static extern IntPtr CreateFileW(string name, uint access, uint share, IntPtr security, uint how, uint flags, IntPtr template);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool GetConsoleScreenBufferInfo(IntPtr screen, out Info info);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
  static extern bool ReadConsoleOutputCharacterW(IntPtr screen, [Out] char[] text, uint length, Coord from, out uint read);
  [DllImport("kernel32.dll", SetLastError = true)]
  static extern bool WriteConsoleInputW(IntPtr input, Key[] keys, uint count, out uint written);
  [DllImport("user32.dll", SetLastError = true)]
  static extern bool PostMessageW(IntPtr window, uint message, IntPtr first, IntPtr second);

  static void Check(bool done, string what) {
    if (!done) throw new Exception(what + " failed, error " + Marshal.GetLastWin32Error());
  }
  static IntPtr Open(string name) {
    IntPtr handle = CreateFileW(name, 0xC0000000, 3, IntPtr.Zero, 3, 0, IntPtr.Zero);
    Check(handle != new IntPtr(-1), "opening " + name);
    return handle;
  }
  static void Attach(uint process) { FreeConsole(); Check(AttachConsole(process), "AttachConsole"); }

  public static void Read(uint process, string file) {
    Attach(process);
    IntPtr screen = Open("CONOUT$");
    Info info;
    Check(GetConsoleScreenBufferInfo(screen, out info), "GetConsoleScreenBufferInfo");
    StringBuilder all = new StringBuilder();
    for (short row = 0; row <= info.Cursor.Y; row++) {
      char[] line = new char[info.Size.X];
      uint read;
      Coord from; from.X = 0; from.Y = row;
      Check(ReadConsoleOutputCharacterW(screen, line, (uint)line.Length, from, out read), "ReadConsoleOutputCharacter");
      all.Append(new string(line, 0, (int)read).TrimEnd()).Append('\n');
    }
    FreeConsole();
    File.WriteAllText(file, all.ToString(), new UTF8Encoding(false));
  }
  public static void Enter(uint process) {
    Attach(process);
    Key[] keys = new Key[2];
    for (int index = 0; index < 2; index++) {
      keys[index].Type = 1; keys[index].Down = index == 0 ? 1 : 0; keys[index].Repeat = 1;
      keys[index].Code = 13; keys[index].Scan = 28; keys[index].Text = 13;
    }
    uint written;
    Check(WriteConsoleInputW(Open("CONIN$"), keys, 2, out written), "WriteConsoleInput");
    FreeConsole();
  }
  // As the cross of the window. Not attached any more by then: Windows ends
  // everything that is.
  public static void Close(uint process) {
    Attach(process);
    IntPtr window = GetConsoleWindow();
    FreeConsole();
    Check(window != IntPtr.Zero, "GetConsoleWindow");
    Check(PostMessageW(window, 0x0010, IntPtr.Zero, IntPtr.Zero), "PostMessage");
  }
}
'@
switch ($Action) {
  'read' { [ProgramWindow]::Read([uint32]$Target, $Output) }
  'enter' { [ProgramWindow]::Enter([uint32]$Target) }
  'close' { [ProgramWindow]::Close([uint32]$Target) }
  default { throw "unknown action $Action" }
}
`;

function windows(work) {
  const systemRoot = process.env.SystemRoot ?? 'C:\\Windows';
  const explorer = path.join(systemRoot, 'explorer.exe');
  const name = 'Classificador-Bancario.exe';
  const helper = path.join(work, 'window.ps1');
  fs.writeFileSync(helper, WINDOWS_HELPER);
  const ask = (action, target, env = process.env) => {
    const output = path.join(work, 'answer.txt');
    fs.rmSync(output, { force: true });
    try {
      run(
        'pwsh',
        ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', helper, action, String(target), output],
        { env },
      );
      return fs.existsSync(output) ? fs.readFileSync(output, 'utf8') : '';
    } catch (error) {
      const reason = /\w+ failed, error \d+/.exec(error.stderr ?? '')?.[0] ?? 'the helper of the window did not work';
      throw new Error(`${action}: ${reason}`);
    } finally {
      // It may have held the text of the window.
      fs.rmSync(output, { force: true });
    }
  };
  const processes = () =>
    run('tasklist', ['/FO', 'CSV', '/NH'])
      .split(/\r?\n/)
      .map((line) => /^"([^"]+)","(\d+)"/.exec(line))
      .filter((found) => found?.[1].toLowerCase() === name.toLowerCase())
      .map((found) => Number(found[2]));
  return {
    opener: 'the Explorer',
    waitsForEnter: true,
    prepare() {
      // Which program shows a console is a setting. This is the window that
      // can be read and closed from here; Windows Terminal is not verified.
      const console = '{B23D10C0-E52E-411E-9D5B-C09FDF709C7D}';
      for (const value of ['DelegationConsole', 'DelegationTerminal']) {
        run('reg', ['add', 'HKCU\\Console\\%%Startup', '/v', value, '/t', 'REG_SZ', '/d', console, '/f']);
      }
    },
    unpack(file, folder) {
      fs.copyFileSync(file, path.join(folder, name));
      return path.join(folder, name);
    },
    libraries(program) {
      const needed = importedLibraries(fs.readFileSync(program));
      expect(needed.length > 0, 'no library was found in the file, so nothing was checked');
      const added = needed.filter((library) => /^(vcruntime|msvcp|concrt|mfc|ucrtbased|lib)/i.test(library));
      expect(added.length === 0, `needs what Windows does not have: ${added.join(', ')}`);
      const missing = needed.filter(
        (library) => !/^(api|ext)-ms-/i.test(library) && !fs.existsSync(path.join(systemRoot, 'System32', library)),
      );
      expect(missing.length === 0, `needs libraries this Windows does not have: ${missing.join(', ')}`);
      return needed.join(', ');
    },
    openPage: (page) => launch(explorer, [page]),
    openProgram: (program) => launch(explorer, [program]),
    /** The same command of the system, without the Explorer that is running. */
    openProgramDirectly: (program) => ask('open', program),
    openWith: (program, settings) => ask('open', program, { ...process.env, ...settings }),
    processes,
    read: () => ask('read', newest(processes())),
    enter: () => ask('enter', newest(processes())),
    close: () => ask('close', newest(processes())),
    /** Who may open what is there, by the numbers Windows gives to accounts. */
    permissions(folder) {
      say(run('icacls', [folder]).trim());
      const me = ask('me', '-').trim();
      const allowed = new Set([me, 'SY', 'BA', 'S-1-5-18', 'S-1-5-32-544']);
      for (const file of [folder, ...fs.readdirSync(folder).map((entry) => path.join(folder, entry))]) {
        const sddl = ask('access', file);
        const entries = [...sddl.matchAll(/\((\w+);[^;)]*;[^;)]*;[^;)]*;[^;)]*;([^;)]+)/g)];
        const others = entries.filter(([, type, who]) => type.startsWith('A') && !allowed.has(who) && !isMe(who, me));
        expect(entries.length > 0, `the permissions of ${path.basename(file)} could not be read`);
        expect(others.length === 0, `${path.basename(file)} can be used by ${others.map(([, , who]) => who).join(', ')}`);
      }
      return 'only this account, the system and the administrators';
    },
  };
}

/** `LA` is how a permission names the first administrator of the computer. */
const isMe = (who, me) => who === 'LA' && me.endsWith('-500');

const newest = (processes) => {
  if (processes.length === 0) throw new Failure('the program is not running');
  return processes.at(-1);
};

/** The libraries that a Windows program names, those it loads late included. */
function importedLibraries(file) {
  const header = file.readUInt32LE(0x3c);
  if (file.toString('latin1', header, header + 4) !== 'PE\0\0') throw new Failure('not a Windows program');
  if (file.readUInt16LE(header + 4) !== 0x8664) throw new Failure('not for x86-64');
  const optional = header + 24;
  const sectionCount = file.readUInt16LE(header + 6);
  const firstSection = optional + file.readUInt16LE(header + 20);
  const offsetOf = (address) => {
    for (let index = 0; index < sectionCount; index += 1) {
      const section = firstSection + index * 40;
      const start = file.readUInt32LE(section + 12);
      const size = file.readUInt32LE(section + 16);
      if (address >= start && address < start + size) return address - start + file.readUInt32LE(section + 20);
    }
    throw new Failure('an address of the file is in no section');
  };
  const names = [];
  const directories = optional + 112;
  // Which table, the size of its entries and where the name is in each.
  for (const [table, size, name] of [
    [1, 20, 12],
    [13, 32, 4],
  ]) {
    const address = file.readUInt32LE(directories + table * 8);
    if (address === 0) continue;
    for (let entry = offsetOf(address); file.readUInt32LE(entry + name) !== 0; entry += size) {
      const text = offsetOf(file.readUInt32LE(entry + name));
      names.push(file.toString('latin1', text, file.indexOf(0, text)));
    }
  }
  return names;
}

function mac(work) {
  const name = 'Classificador-Bancario';
  const screen = path.join(work, 'screen.txt');
  /** The commands of `ps` are full paths; `pgrep` sees only 16 characters. */
  const running = (isIt) =>
    run('ps', ['-axww', '-o', 'pid=,comm='])
      .split('\n')
      .map((line) => /^\s*(\d+)\s+(.*)$/.exec(line))
      .filter((found) => found && isIt(found[2]))
      .map((found) => Number(found[1]));
  return {
    opener: 'the Finder',
    waitsForEnter: false,
    prepare() {
      // A Terminal that is ended would ask about its earlier windows.
      run('defaults', ['write', 'com.apple.Terminal', 'NSQuitAlwaysKeepsWindows', '-bool', 'false']);
      run('defaults', ['write', 'com.apple.Terminal', 'ApplePersistenceIgnoreState', '-bool', 'true']);
    },
    unpack(file, folder) {
      run('ditto', ['-x', '-k', file, folder]);
      const found = fs.readdirSync(folder);
      expect(found.length === 1 && found[0] === name, `the zip has ${found.length} files, or another name`);
      const program = path.join(folder, name);
      expect((fs.statSync(program).mode & 0o111) === 0o111, 'the file lost the permission to run');
      return program;
    },
    libraries(program) {
      const processors = run('lipo', ['-archs', program]).trim().split(/\s+/).sort();
      expect(processors.join() === 'arm64,x86_64', `is for ${processors.join(', ')}`);
      run('codesign', ['--verify', '--strict', '--all-architectures', program]);
      for (const processor of processors) {
        const needed = run('otool', ['-arch', processor, '-L', program])
          .split('\n')
          .slice(1)
          .map((line) => line.trim().split(' (')[0])
          .filter(Boolean);
        expect(needed.length > 0, `no library was found for ${processor}, so nothing was checked`);
        const added = needed.filter((library) => !/^\/(usr\/lib|System\/Library)\//.test(library));
        expect(added.length === 0, `${processor} needs ${added.join(', ')}`);
        const oldest = /minos (\S+)|version (\d+\.\S*)/.exec(run('vtool', ['-arch', processor, '-show-build', program]));
        expect(['11.0', '11.0.0'].includes(oldest?.[1] ?? oldest?.[2]), `${processor} does not run on macOS 11`);
      }
      return `${processors.join(' and ')}, macOS 11 or later, signature valid`;
    },
    openPage: (page) => launch('open', [page]),
    openProgram: (program) => launch('open', [program]),
    /** In a Terminal too, with settings; what it shows is kept in a file. */
    openWith(program, settings) {
      const quoted = (text) => `'${text.replaceAll("'", `'\\''`)}'`;
      const file = path.join(work, 'com definições.command');
      const lines = Object.entries(settings).map(([key, value]) => `export ${key}=${quoted(value)}`);
      fs.rmSync(screen, { force: true });
      lines.unshift('#!/bin/sh', 'umask 077');
      // `-t 0`: written at once, and not every 30 seconds.
      lines.push(`exec script -q -t 0 ${quoted(screen)} ${quoted(program)}`, '');
      fs.writeFileSync(file, lines.join('\n'), { mode: 0o700 });
      launch('open', [file]);
    },
    processes: () => running((command) => command.endsWith(`/${name}`)),
    read: () => fs.readFileSync(screen, 'utf8'),
    /** The window goes with the Terminal: to close only it needs a permission
     * that somebody has to give on the screen. */
    close() {
      const terminals = running((command) => command.endsWith('/Terminal.app/Contents/MacOS/Terminal'));
      expect(terminals.length > 0, 'the Terminal is not running');
      terminals.forEach((terminal) => process.kill(terminal, 'SIGTERM'));
    },
    permissions(folder) {
      const mode = (file) => (fs.statSync(file).mode & 0o777).toString(8);
      expect(mode(folder) === '700', `the folder has ${mode(folder)}`);
      const files = fs.readdirSync(folder);
      const open = files.filter((file) => mode(path.join(folder, file)) !== '600');
      expect(files.length > 0 && open.length === 0, `not only for the owner: ${open.join(', ')}`);
      return `folder 700, ${files.length} files 600`;
    },
  };
}

// ---- the program that is running ------------------------------------------------

const readIn = (folder, name) => {
  try {
    return fs.readFileSync(path.join(folder, name), 'utf8');
  } catch {
    return '';
  }
};

/** Its log, which has no personal data. Empty for a line still being written. */
const logOf = (folder) =>
  readIn(folder, 'bank-classifier.log')
    .split('\n')
    .filter((line) => line.endsWith('}'))
    .map((line) => JSON.parse(line));
const pagesIn = (folder) => logOf(folder).filter((line) => line.route === '/api/session' && line.status === 204).length;

/**
 * Waits for the program to answer on this folder, with a token that is not
 * `before`. Asks for its health and never for the session: a line about the
 * session in the log has to come from the browser.
 */
async function answering(folder, before = '') {
  return until(START_LIMIT, async () => {
    const [origin, token] = [readIn(folder, 'session.address'), readIn(folder, 'session.token')];
    if (!origin || token.length !== 64 || token === before) return undefined;
    const answer = await fetch(`${origin}/api/health`, { signal: AbortSignal.timeout(2000) }).catch(() => undefined);
    return answer?.status === 200 ? { origin, token } : undefined;
  });
}

async function api({ origin, token }, method, route, body) {
  const headers = { Authorization: `Bearer ${token}`, Origin: origin };
  const isForm = body instanceof FormData;
  if (body && !isForm) headers['Content-Type'] = 'application/json';
  const answer = await fetch(`${origin}/api${route}`, {
    method,
    headers,
    body: isForm || !body ? body : JSON.stringify(body),
    signal: AbortSignal.timeout(30_000),
  });
  expect(answer.ok, `${method} ${route.split('?')[0]} was answered with ${answer.status}`);
  return answer.json();
}

async function importInto(instance, account, file) {
  const form = (mapping) => {
    const parts = new FormData();
    parts.append('account_id', account);
    parts.append('file', new Blob([file]), 'extrato.csv');
    if (mapping) parts.append('mapping', JSON.stringify(mapping));
    return parts;
  };
  const preview = await api(instance, 'POST', '/imports/preview', form());
  const mapping = preview.proposed_mapping ?? preview.remembered_mapping;
  return api(instance, 'POST', '/imports', form(mapping));
}

/** An account, invented movements, a category set by hand and a rule. */
async function enterData(instance) {
  const account = await api(instance, 'POST', '/accounts', { name: 'Conta à ordem', type: 'checking' });
  const { import: imported } = await importInto(instance, account.id, bankExport());
  expect(imported.added_count === 3, 'the three invented movements were not imported');
  const categories = await api(instance, 'GET', '/categories');
  const { items } = await api(instance, 'GET', '/transactions?limit=200');
  const category = categories.find(({ name }) => name === 'Lazer e cultura');
  const movement = items.find(({ description }) => description.includes('FARMÁCIA'));
  await api(instance, 'PUT', `/transactions/${movement.id}/category`, { category_id: category.id });
  await api(instance, 'POST', '/rules', { text: 'GINASIO', direction: 'both', category_id: category.id });
}

/** Everything she entered, to compare one version with another. */
async function everything(instance) {
  const all = {};
  for (const route of ['/accounts', '/categories', '/rules?limit=200', '/imports', '/transactions?limit=200']) {
    all[route] = JSON.stringify(await api(instance, 'GET', route));
  }
  return all;
}

function expectTheSame(before, now) {
  const changed = Object.keys(before).filter((route) => before[route] !== now[route]);
  expect(changed.length === 0, `not as they were: ${changed.join(', ')}`);
}

/** Ends what is left of the program, whatever its window is doing. */
async function stop(system) {
  system.processes().forEach((left) => process.kill(left));
  expect(await until(STOP_LIMIT, () => system.processes().length === 0), 'it could not be stopped');
}

/** Compared without spaces: a window breaks its lines where it likes. */
const squeezed = (text) => text.replace(/\s+/g, '');
async function expectShown(system, lines, limit = 10_000) {
  let missing = lines;
  await until(limit, () => {
    const shown = squeezed(system.read());
    missing = lines.filter((line) => !shown.includes(squeezed(line)));
    return missing.length === 0;
  });
  // The lines expected, which are in the code; not what the window has.
  expect(missing.length === 0, `the window does not show: "${missing.join('" and "')}"`);
}

const startedLines = (version, address) => [
  `Classificador Bancário, versão ${version}`,
  'A aplicação abriu no seu navegador. Deixe esta janela aberta enquanto a usa.',
  'Para terminar, feche esta janela. Os seus dados ficam guardados.',
  'Se a página não abriu, copie este endereço para o navegador:',
  ...(address ? [address] : []),
];

// ---- the checks -----------------------------------------------------------------

/**
 * Whether this machine opens a page at all, without the product: a page of
 * ours, in a folder with a space and accents, that leads to a server of ours.
 */
async function machineOpensPages(system, work) {
  let arrived = false;
  const server = createServer((request, response) => {
    arrived ||= request.url === '/chegou';
    response.setHeader('Content-Type', 'text/html; charset=utf-8').end('<!doctype html><title>x</title>');
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const folder = path.join(work, 'Página da Conceição');
  fs.mkdirSync(folder);
  const page = path.join(folder, 'página.html');
  const address = `http://127.0.0.1:${server.address().port}/chegou`;
  fs.writeFileSync(page, `<!doctype html><meta charset="utf-8"><meta http-equiv="refresh" content="0; url=${address}">`);
  system.openPage(page);
  await until(PAGE_LIMIT, () => arrived);
  server.close();
  server.closeAllConnections();
  return arrived;
}

let cleanUp = async () => {};

async function main([file, version, otherProgram]) {
  const folder = defaultDataDir();
  if (process.env.GITHUB_ACTIONS !== 'true' || !version || !otherProgram) {
    throw new Error('runs only on a machine of GitHub Actions: check-program.mjs <file> <version> <other program>');
  }
  // The program would obey it: with another folder, that one would be opened.
  const setting = Object.keys(process.env).find((name) => /^BANK_CLASSIFIER_/i.test(name));
  if (setting) throw new Error(`refused: ${setting} is set`);
  if (!fs.existsSync(otherProgram)) throw new Error('the program of the Rust suite is missing: see that suite');
  if (fs.existsSync(folder)) throw new Error('refused: this account has a data folder already');
  const systems = { win32: windows, darwin: mac };
  if (!systems[process.platform]) throw new Error('only for Windows and macOS');

  const work = fs.mkdtempSync(path.join(process.env.RUNNER_TEMP ?? tmpdir(), 'check-program-'));
  const system = systems[process.platform](work);
  const { opener } = system;
  cleanUp = async () => {
    await stop(system);
    removeDataDir(work);
  };
  const programFolder = path.join(work, 'Transferências da Conceição');
  fs.mkdirSync(programFolder);

  let program;
  const isUnpacked = await check('TC-8 the file is what it says and needs only what the system has', () => {
    system.prepare();
    program = system.unpack(file, programFolder);
    return system.libraries(program);
  });
  if (!isUnpacked && !program) return;

  const opensPages = await machineOpensPages(system, work);
  if (!opensPages) say('This machine did not open even a page of the check in a browser.');
  const expectPage = async (where, more = 0) => {
    const presented = await until(opensPages ? PAGE_LIMIT : 5_000, () => pagesIn(where) > more);
    if (!presented && !opensPages) throw new NotVerified('this machine opens no page in a browser, not even one of the check');
    expect(presented, 'a page of the check opened in the browser, and the one of the program did not present its token');
  };

  // As a person opens it, and with a second way for a machine without a desktop.
  let open = system.openProgram;
  const start = async (where = folder) => {
    const before = readIn(where, 'session.token');
    open(program);
    const instance = await answering(where, before);
    expect(instance, `it did not start within ${START_LIMIT / 1000} seconds`);
    return instance;
  };
  /** Closes the window and says how long the program took to end. */
  const close = async (where) => {
    const asked = Date.now();
    system.close();
    const ended = await until(STOP_LIMIT, () => system.processes().length === 0);
    expect(ended, `still running ${STOP_LIMIT / 1000} seconds after its window was closed`);
    const seconds = ((Date.now() - asked) / 1000).toFixed(1);
    const left = SESSION_FILES.filter((name) => fs.existsSync(path.join(where, name)));
    expect(left.length === 0, `it left ${left.join(', ')}: it was ended before it finished`);
    const last = logOf(where).at(-1);
    expect(last?.event === 'app_stopped', 'the last line of its log is not the stop');
    return `ended in ${seconds} s${last.cause ? `, ${last.cause}` : ''}`;
  };

  let instance;
  await check(`TC-9 opened by ${opener}, it starts in the default data folder`, async () => {
    open(program);
    instance = await answering(folder);
    if (instance || !system.openProgramDirectly) return expect(instance, 'it did not start');
    open = system.openProgramDirectly;
    instance = await start();
    throw new NotVerified('the Explorer of this machine did not open it; the same command of the system did');
  });
  if (!instance) {
    record('FAIL', 'everything that needs the program open', 'not run, because it did not start');
    return;
  }

  await check('TC-9 the version is the one of this build', () => {
    expect(readIn(folder, 'session.version') === version, `it says another version than ${version}`);
    return version;
  });
  await check('TC-9 the folder and its files are only for this account', () => system.permissions(folder));
  await check('TC-9 the page opens by itself in the browser and presents the token', () => expectPage(folder));
  if (system.waitsForEnter) {
    await check('Behavior 3 the window shows the version and what to do', async () => {
      await expectShown(system, startedLines(version, `${instance.origin}/#token=${instance.token}`));
      return version;
    });
  }
  await check('TC-2 opened again, it shows the page of the one that is running', async () => {
    const pages = pagesIn(folder);
    open(program);
    await expectPage(folder, pages);
    const alone = await until(STOP_LIMIT, () => system.processes().length === 1);
    expect(alone, 'the second one did not end');
    expect(readIn(folder, 'session.token') === instance.token, 'the session files changed');
  });
  await check('TC-4 closing the window ends the program', () => close(folder));

  let before;
  const other = spawn(otherProgram, [], { stdio: 'ignore', env: process.env });
  const otherEnded = new Promise((resolve) => {
    other.once('exit', resolve);
    other.once('error', resolve);
  });
  await check('TC-2 another version that is running is said, and left alone', async () => {
    const running = await answering(folder);
    expect(running, 'the program that makes the data did not start');
    expect(readIn(folder, 'session.version') !== version, 'the two programs have the same version');
    await enterData(running);
    before = await everything(running);
    if (system.waitsForEnter) {
      open(program);
      expect(await until(START_LIMIT, () => system.processes().length === 1), 'it did not open');
      await expectShown(system, ['Está aberta outra versão do Classificador Bancário.', ENTER]);
      system.enter();
    } else {
      system.openWith(program, {});
      expect(await until(START_LIMIT, () => readInFile(system) !== ''), 'it did not open');
      await expectShown(system, ['Está aberta outra versão do Classificador Bancário.']);
    }
    expect(await until(STOP_LIMIT, () => system.processes().length === 0), 'it did not end');
    expectTheSame(before, await everything(running));
  });
  other.kill('SIGINT');
  await otherEnded;

  await check('TC-10 the data of another version is all there', async () => {
    expect(before, 'there is no data to compare');
    instance = await start();
    expectTheSame(before, await everything(instance));
    return 'made by a program of the same commit with another version; one of an earlier commit is not verified here';
  });
  await check('TC-4 what was saved before the window was closed is there at the next start', async () => {
    await api(instance, 'POST', '/accounts', { name: 'Conta criada antes de fechar', type: 'checking' });
    const saved = await everything(instance);
    const took = await close(folder);
    instance = await start();
    expectTheSame(saved, await everything(instance));
    await close(folder);
    return took;
  });

  await check('Behavior 2 the page opens from a folder with a space and accents', async () => {
    const accented = path.join(work, 'Dados da Conceição');
    system.openWith(program, { BANK_CLASSIFIER_DATA_DIR: accented });
    const running = await answering(accented);
    expect(running, 'it did not start');
    await expectShown(system, startedLines(version, `${running.origin}/#token=${running.token}`));
    try {
      await expectPage(accented);
    } finally {
      // How a window is closed was checked above.
      await stop(system);
    }
    return `the window shows ${version}`;
  });

  if (system.waitsForEnter) {
    await check('TC-3 a start that is refused shows its code and waits for Enter', async () => {
      system.openWith(program, { BANK_CLASSIFIER_PORT: 'http' });
      expect(await until(START_LIMIT, () => system.processes().length === 1), 'it did not open, or it did not wait');
      await expectShown(system, ['Uma definição não é válida.', 'Código: setting_invalid', ENTER]);
      await pause(1_000);
      expect(system.processes().length === 1, 'it did not wait for Enter');
      system.enter();
      expect(await until(STOP_LIMIT, () => system.processes().length === 0), 'Enter did not close it');
    });
  }

}

const readInFile = (system) => {
  try {
    return system.read();
  } catch {
    return '';
  }
};

function summary() {
  const machine = `${process.env.MACHINE ?? process.platform} (${process.arch})`;
  const cell = (text) => hidden(text).replaceAll('|', '\\|').replaceAll('\n', ' ');
  const rows = results.map(({ state, name, note }) => `| ${state} | ${cell(name)} | ${cell(note)} |`);
  const lines = [`### The delivered file on ${machine}`, '', '| | Check | |', '|---|---|---|', ...rows, ''];
  if (process.env.GITHUB_STEP_SUMMARY) fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${lines.join('\n')}\n`);
}

export { hidden, importedLibraries };

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main(process.argv.slice(2)).catch((error) => record('FAIL', 'the check', error.message));
  try {
    await cleanUp();
  } catch (error) {
    say(`not everything was cleaned up: ${error.message}`);
  }
  summary();
  const count = (state) => results.filter((result) => result.state === state).length;
  say(`check-program: ${count('PASS')} passed, ${count('FAIL')} failed, ${count('NOT VERIFIED')} not verified`);
  // The browser and the Terminal that were opened are not waited for.
  process.exit(count('FAIL') === 0 && count('PASS') > 0 ? 0 : 1);
}
