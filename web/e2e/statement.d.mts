import type { Locator } from '@playwright/test';

export const ACCOUNT_NUMBER: string;
export const OPENING_BALANCE: string;
export const FOOTER: string;
export const HEADER: string[];
export const ROW_BALANCE: string;
type Movement = readonly [day: string, description: string, amount: string];
type Rows = readonly (readonly string[])[];
export const MOVEMENTS: readonly Movement[];
export const CARD_MOVEMENTS: readonly Movement[];
export function cardExport(movements?: readonly Movement[]): Uint8Array;
export const IMAGE: Uint8Array;
export function bankExport(movements?: readonly Movement[], extraRows?: Rows, header?: readonly string[]): Uint8Array;
export function table(rows: Rows, encoding?: 'utf8' | 'latin1'): Uint8Array;
export function inMemory(name: string, content: Uint8Array): Parameters<Locator['setInputFiles']>[0];
export function spreadsheet(name: string): string;
export type FilesFolder = {
  save: (name: string, content: Uint8Array | string) => string;
  remove: () => void;
};
export function filesFolder(): FilesFolder;
