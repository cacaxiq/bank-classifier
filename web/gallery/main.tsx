// Development only: `vite build` starts from web/index.html and never gets here.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { MemoryRouter } from 'react-router';
import '../src/styles.css';
import { Components } from './Components';
import './gallery.css';
import {
  ImportColumnsSample,
  ImportFileSample,
  ImportMoneyInSample,
  ImportNothingNewSample,
  ImportResultSample,
  ImportUnknownSample,
} from './import-samples';
import { AccountsSample, FirstRunSample } from './samples';
import {
  AllCategorizedSample,
  CorrectedSample,
  EarlierRuleSample,
  FailedPageSample,
  FilteredSample,
  HeldBackSample,
  LoadingSample,
  MonthSample,
  NoTransactionsSample,
  NothingYetSample,
  NotSavedSample,
  RuleAloneSample,
  RuleHeldBackSample,
  RuleLongSample,
  RuleSample,
  RuleShortSample,
  UncategorizedSample,
  UndoSample,
  YearSample,
} from './transactions-samples';
import { undoViews } from './undo-samples';

const views = {
  components: { path: '/', view: <Components /> },
  'first-run': { path: '/', view: <FirstRunSample /> },
  accounts: { path: '/', view: <AccountsSample /> },
  'import-file': { path: '/importar', view: <ImportFileSample /> },
  'import-columns': { path: '/importar', view: <ImportColumnsSample /> },
  'import-unknown': { path: '/importar', view: <ImportUnknownSample /> },
  'import-money-in': { path: '/importar', view: <ImportMoneyInSample /> },
  'import-nothing-new': { path: '/importar', view: <ImportNothingNewSample /> },
  'import-result': { path: '/importar', view: <ImportResultSample /> },
  transactions: { path: '/movimentos', view: <MonthSample /> },
  'transactions-year': { path: '/movimentos', view: <YearSample /> },
  'transactions-uncategorized': { path: '/movimentos', view: <UncategorizedSample /> },
  'transactions-empty': { path: '/movimentos', view: <NoTransactionsSample /> },
  'transactions-loading': { path: '/movimentos', view: <LoadingSample /> },
  'transactions-failed': { path: '/movimentos', view: <FailedPageSample /> },
  'transactions-corrected': { path: '/movimentos', view: <CorrectedSample /> },
  'transactions-earlier-rule': { path: '/movimentos', view: <EarlierRuleSample /> },
  'transactions-undo': { path: '/movimentos', view: <UndoSample /> },
  'transactions-not-saved': { path: '/movimentos', view: <NotSavedSample /> },
  'transactions-nothing-yet': { path: '/movimentos', view: <NothingYetSample /> },
  'transactions-held-back': { path: '/movimentos', view: <HeldBackSample /> },
  'transactions-filtered': { path: '/movimentos', view: <FilteredSample /> },
  'transactions-all-categorized': { path: '/movimentos', view: <AllCategorizedSample /> },
  rule: { path: '/movimentos', view: <RuleSample /> },
  'rule-held-back': { path: '/movimentos', view: <RuleHeldBackSample /> },
  'rule-alone': { path: '/movimentos', view: <RuleAloneSample /> },
  'rule-short': { path: '/movimentos', view: <RuleShortSample /> },
  'rule-long': { path: '/movimentos', view: <RuleLongSample /> },
  ...undoViews,
};

// ?view=first-run&theme=dark
const query = new URLSearchParams(window.location.search);
const theme = query.get('theme');
if (theme) {
  document.documentElement.dataset.theme = theme;
}
const name = query.get('view') ?? 'components';
const { path, view } = views[name in views ? (name as keyof typeof views) : 'components'];

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <MemoryRouter initialEntries={[path]}>{view}</MemoryRouter>
  </StrictMode>,
);
