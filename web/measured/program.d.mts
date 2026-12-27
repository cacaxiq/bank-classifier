import type { Seen } from './connections.mjs';

export type Program = {
  folder: string;
  open: () => Promise<string>;
  close: () => Promise<void>;
  connections: () => Seen;
  written: () => string;
  kept: () => string;
  remove: () => Promise<void>;
};
export function newProgram(): Program;
