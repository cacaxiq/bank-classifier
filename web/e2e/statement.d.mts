export const ACCOUNT_NUMBER: string;
export const OPENING_BALANCE: string;
export const FOOTER: string;
export const HEADER: string[];
export const ROW_BALANCE: string;
type Movement = readonly [day: string, description: string, amount: string];
type Rows = readonly (readonly string[])[];
export const MOVEMENTS: readonly Movement[];
export const IMAGE: Uint8Array;
export function bankExport(movements?: readonly Movement[], extraRows?: Rows): Uint8Array;
export function table(rows: Rows, encoding?: 'utf8' | 'latin1'): Uint8Array;
export type FilesFolder = {
  save: (name: string, content: Uint8Array | string) => string;
  remove: () => void;
};
export function filesFolder(): FilesFolder;
