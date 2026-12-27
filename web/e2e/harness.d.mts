export type Engine = 'chromium' | 'firefox' | 'webkit';
type Environment = Record<string, string | undefined>;
/** One running instance: its address, without a final slash, and its data folder. */
export type Application = { origin: string; folder: string };

export function selectedEngines(env?: Environment): Engine[];
export function programPath(env?: Environment, platform?: string): string;
export function defaultDataDir(env?: Environment, platform?: string): string;
export function assertNotDefaultDataDir(folder: string, env?: Environment): void;
export const START_LIMIT_MS: number;
export const SYSTEM: string;
export function newDataDir(): string;
export function removeDataDir(folder: string): void;
export function readToken(folder: string): string;
export function openingPage(folder: string): { address: string; content: string };
export function sharedApplication(env?: Environment): Application;
export function startApplication(options?: {
  env?: Environment;
  dataDir?: string | null;
  launch?: (...parameters: never[]) => unknown;
}): Promise<Application & { stop: () => Promise<void> }>;
