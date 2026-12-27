import { messages } from '../messages';
import type { IconName } from './Icon';

export type NavigationEntry = { path: string; label: string; icon: IconName; ready: boolean };
export type NavigationGroup = { label: string; entries: readonly NavigationEntry[] };

const { groups, entries } = messages.navigation;

/**
 * The whole navigation, in its final order. An entry is shown only when its
 * screen exists: the spec that delivers the screen sets `ready` to true.
 */
export const navigation: readonly NavigationGroup[] = [
  {
    label: groups.daily,
    entries: [
      { path: '/movimentos', label: entries.transactions, icon: 'list', ready: false },
      { path: '/importar', label: entries.import, icon: 'upload', ready: false },
      { path: '/grupos', label: entries.groups, icon: 'stack', ready: false },
    ],
  },
  {
    label: groups.analysis,
    entries: [
      { path: '/relatorio', label: entries.report, icon: 'bars', ready: false },
      { path: '/evolucao', label: entries.evolution, icon: 'trend', ready: false },
    ],
  },
  {
    label: groups.setup,
    entries: [
      { path: '/categorias', label: entries.categories, icon: 'tag', ready: false },
      { path: '/regras', label: entries.rules, icon: 'rule', ready: false },
      { path: '/contas', label: entries.accounts, icon: 'wallet', ready: false },
      { path: '/historico', label: entries.history, icon: 'history', ready: false },
      { path: '/definicoes', label: entries.settings, icon: 'settings', ready: false },
    ],
  },
];
