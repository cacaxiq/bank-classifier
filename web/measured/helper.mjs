// A small process with one connection, for the checks of the checks.
import { spawn } from 'node:child_process';
import { networkInterfaces } from 'node:os';
import { watchConnections } from './connections.mjs';

const SCRIPTS = {
  listen: (address) => `require('net').createServer().listen(0, '${address}')`,
  // Again and again: a firewall can refuse at once.
  connect: (address) =>
    `const go = () => { const s = require('net').connect(9, '${address}'); s.on('error', () => setTimeout(go, 5)); }; go(); go(); go()`,
};

export const helper = {
  hasNetwork: () => Object.values(networkInterfaces()).flat().some(({ internal }) => !internal),
  /** What is seen of a process that listens on an address, or that connects to it. */
  async lookAt(what) {
    const [[kind, address]] = Object.entries(what);
    const child = spawn(process.execPath, ['-e', SCRIPTS[kind](address)], { stdio: 'ignore' });
    try {
      await new Promise((resolve, reject) => child.once('spawn', resolve).once('error', reject));
      const watch = watchConnections(child.pid);
      // Long enough for the first look of the slowest system, which starts another program for it.
      await new Promise((resolve) => setTimeout(resolve, process.platform === 'win32' ? 15_000 : 3_000));
      return await watch.stop();
    } finally {
      child.kill();
    }
  },
};
