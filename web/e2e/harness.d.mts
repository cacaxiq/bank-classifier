export type Engine = 'chromium' | 'firefox' | 'webkit';
type Environment = Record<string, string | undefined>;

export const PORT: number;
export const ORIGIN: string;
export function selectedEngines(env?: Environment): Engine[];
export function defaultDataDir(env?: Environment, platform?: string): string;
export function assertNotDefaultDataDir(folder: string, env?: Environment): void;
export function readToken(): string;
export function startApplication(options?: {
  env?: Environment;
  launch?: (...parameters: never[]) => unknown;
}): Promise<() => Promise<void>>;
