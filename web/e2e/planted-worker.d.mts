export type Seen = { url: string; authorization: string | null };
export const PLANTED: string;
export function holdAddress(origin: string, seen: Seen[]): Promise<() => void>;
