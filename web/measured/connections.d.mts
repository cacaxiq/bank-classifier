type Connection = { local: string; remote: string };
export function elsewhereOf(connections: readonly Connection[]): string[];
export function ofProc(table: string, sockets: ReadonlySet<string>): Connection[];
export function ofLsof(text: string): Connection[];
export function ofWindows(text: string): Connection[];
export type Seen = { looks: number; elsewhere: string[] };
export function watchConnections(pid: number, system?: string): { stop: () => Promise<Seen> };
