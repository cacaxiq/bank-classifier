// The file under test, on a folder of its own that outlives a stop, with what
// it writes kept in another one: only here, and gone at the end.
import { spawn } from 'node:child_process';
import { closeSync, existsSync, mkdtempSync, openSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { newDataDir, programPath, removeDataDir, startApplication } from '../e2e/harness.mjs';
import { watchConnections } from './connections.mjs';

export function newProgram() {
  const program = programPath();
  if (!existsSync(program)) {
    throw new Error(`The program to measure is missing: ${program}`);
  }
  const folder = newDataDir();
  const outside = mkdtempSync(path.join(tmpdir(), 'bank-classifier-output-'));
  const output = path.join(outside, 'output.txt');
  let running;
  let watch;
  const seen = { looks: 0, elsewhere: [] };

  return {
    folder,
    /** Opens it, on what it had. Returns its address. */
    async open() {
      running = await startApplication({
        dataDir: folder,
        launch(file, parameters, { env }) {
          const written = openSync(output, 'a');
          const child = spawn(file, parameters, { env, stdio: ['ignore', written, written] });
          closeSync(written);
          // From its first moment: it is there that a program would ask for a newer version.
          if (child.pid !== undefined) watch = watchConnections(child.pid);
          return child;
        },
      });
      return running.origin;
    },
    async close() {
      const now = await watch?.stop();
      watch = undefined;
      if (now) {
        seen.looks += now.looks;
        seen.elsewhere = [...new Set([...seen.elsewhere, ...now.elsewhere])];
      }
      await running?.stop();
      running = undefined;
    },
    /** Of all the times it was open. */
    connections: () => seen,
    /** What it wrote: its output and, if it has one, its log. */
    written: () =>
      [output, ...readdirSync(folder).filter((name) => name.includes('.log')).map((name) => path.join(folder, name))].map(
        (file) => readFileSync(file, 'utf8'),
      ).join('\n'),
    /** Every file of the data folder, as text. */
    kept: () =>
      readdirSync(folder, { recursive: true, withFileTypes: true })
        .filter((entry) => entry.isFile())
        .map((entry) => {
          try {
            return readFileSync(path.join(entry.parentPath, entry.name), 'utf8');
          } catch (error) {
            // Of the open program: one it has just removed or, on Windows, one it keeps for itself. Closed, every one is read.
            if (running && ['ENOENT', 'EBUSY', 'EPERM', 'EACCES'].includes(error.code)) return '';
            throw error;
          }
        })
        .join('\n'),
    async remove() {
      await this.close();
      removeDataDir(folder);
      rmSync(outside, { recursive: true, force: true, maxRetries: 6, retryDelay: 100 });
    },
  };
}
