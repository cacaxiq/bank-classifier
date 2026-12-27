import type { Seen } from './connections.mjs';

export const helper: {
  hasNetwork: () => boolean;
  lookAt: (what: { listen: string } | { connect: string }) => Promise<Seen>;
};
