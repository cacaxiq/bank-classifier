// The connections of a process, looked at every second, on the three systems
// (SP-022 Behavior 4). Only 127.0.0.1 is accepted, at both ends.
import { spawn } from 'node:child_process';
import { readdirSync, readFileSync, readlinkSync } from 'node:fs';

const LOOPBACK = '127.0.0.1';
const EVERY_MS = 1000;
/** The other end of what only listens, or of a socket without another end. */
const NOBODY = ['0.0.0.0', '::', '*', ''];

/** The addresses of `{ local, remote }` that are not this computer talking to itself. */
export const elsewhereOf = (connections) =>
  connections.flatMap(({ local, remote }) => [
    ...(local === LOOPBACK ? [] : [local]),
    ...(remote === LOOPBACK || NOBODY.includes(remote) ? [] : [remote]),
  ]);

/** `0100007F` or its form of 32 digits: groups of four bytes, each backwards. */
function addressOfHex(hex) {
  const bytes = hex.match(/.{8}/g).flatMap((group) => group.match(/../g).reverse());
  if (bytes.length === 4) {
    return bytes.map((byte) => parseInt(byte, 16)).join('.');
  }
  if (bytes.every((byte) => byte === '00')) {
    return '::';
  }
  if (bytes.slice(0, 12).join('') === '00000000000000000000ffff'.toUpperCase()) {
    return bytes.slice(12).map((byte) => parseInt(byte, 16)).join('.');
  }
  return bytes.join('').match(/.{4}/g).join(':').toLowerCase();
}

/** The lines of `/proc/net/tcp` and the like that are of these sockets. */
export const ofProc = (table, sockets) =>
  table
    .split('\n')
    .slice(1)
    .map((line) => line.trim().split(/\s+/))
    .filter((fields) => sockets.has(fields[9]))
    .map((fields) => ({
      local: addressOfHex(fields[1].split(':')[0]),
      remote: addressOfHex(fields[2].split(':')[0]),
    }));

function lookOnLinux(pid) {
  const sockets = new Set(
    readdirSync(`/proc/${pid}/fd`).flatMap((name) => {
      try {
        return /^socket:\[(\d+)\]$/.exec(readlinkSync(`/proc/${pid}/fd/${name}`))?.[1] ?? [];
      } catch {
        // Closed meanwhile.
        return [];
      }
    }),
  );
  return ['tcp', 'tcp6', 'udp', 'udp6'].flatMap((name) => {
    try {
      return ofProc(readFileSync(`/proc/${pid}/net/${name}`, 'utf8'), sockets);
    } catch (error) {
      // A machine without IPv6 has no table of it.
      if (error.code === 'ENOENT') return [];
      throw error;
    }
  });
}

const withoutPort = (address) => address.replace(/:[^:]*$/, '').replace(/^\[(.*)\]$/, '$1');
/** The names `lsof -Fn` gives: `n127.0.0.1:52000->127.0.0.1:52001`, `n*:80`. */
export const ofLsof = (text) =>
  text
    .split('\n')
    .filter((line) => line.startsWith('n'))
    .map((line) => {
      const [local, remote = ''] = line.slice(1).split('->');
      return { local: withoutPort(local), remote: withoutPort(remote) };
    });

/** The lines `local remote state` that the command for Windows writes. `Bound` has no other end, and is no connection. */
export const ofWindows = (text) =>
  text
    .split(/\r?\n/)
    .map((line) => line.trim().split(' '))
    .filter((fields) => fields.length === 3 && fields[2] !== 'Bound')
    .map(([local, remote]) => ({ local, remote }));

const END_OF_LOOK = 'looked';
/** One command that goes on looking, because starting one each second would slow what is measured. */
const COMMANDS = {
  darwin: (pid) => ['/bin/sh', ['-c', `while :; do lsof -nP -a -i -p ${pid} -Fn; echo ${END_OF_LOOK}; sleep 1; done`], ofLsof],
  win32: (pid) => [
    'powershell.exe',
    [
      '-NoProfile',
      '-NonInteractive',
      '-Command',
      `while ($true) { Get-NetTCPConnection -OwningProcess ${pid} -ErrorAction SilentlyContinue | ` +
        "ForEach-Object { '{0} {1} {2}' -f $_.LocalAddress, $_.RemoteAddress, $_.State }; " +
        `'${END_OF_LOOK}'; Start-Sleep -Seconds 1 }`,
    ],
    ofWindows,
  ],
};

/**
 * Looks at the process until `stop`, which answers how many looks saw a
 * connection of it, and the addresses that are not this computer. A look that
 * sees nothing proves nothing, and is not counted: the program always listens.
 */
export function watchConnections(pid, system = process.platform) {
  let looks = 0;
  const elsewhere = new Set();
  const take = (connections) => {
    looks += connections.length > 0 ? 1 : 0;
    elsewhereOf(connections).forEach((address) => elsewhere.add(address));
  };
  const answer = () => ({ looks, elsewhere: [...elsewhere] });

  if (system === 'linux') {
    const look = () => {
      try {
        take(lookOnLinux(pid));
      } catch (error) {
        // The process has ended.
        if (!['ENOENT', 'ESRCH'].includes(error.code)) throw error;
      }
    };
    look();
    const timer = setInterval(look, EVERY_MS);
    return {
      async stop() {
        clearInterval(timer);
        look();
        return answer();
      },
    };
  }

  const [command, parameters, read] = COMMANDS[system](pid);
  const child = spawn(command, parameters, { stdio: ['ignore', 'pipe', 'ignore'] });
  let failure;
  let waiting = '';
  child.on('error', (error) => (failure = error));
  child.stdout.setEncoding('utf8').on('data', (text) => {
    const parts = (waiting + text).split(END_OF_LOOK);
    waiting = parts.pop();
    parts.forEach((part) => take(read(part)));
  });
  return {
    async stop() {
      if (failure) throw failure;
      const ended = new Promise((resolve) => child.once('exit', resolve));
      child.kill();
      await ended;
      return answer();
    },
  };
}
