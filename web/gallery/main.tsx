// Development only: `vite build` starts from web/index.html and never gets here.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { MemoryRouter } from 'react-router';
import '../src/styles.css';
import { categoryViews } from './category-samples';
import { Components } from './Components';
import './gallery.css';
import {
  ImportCardRememberedSample,
  ImportCardSample,
  ImportCardWrongSample,
  ImportColumnsSample,
  ImportFailedElsewhereSample,
  ImportFileSample,
  ImportLayoutChangedSample,
  ImportLeftOutSample,
  ImportLikeCheckingSample,
  ImportMoneyInSample,
  ImportNothingNewSample,
  ImportOtherAccountRememberedSample,
  ImportOtherAccountSample,
  ImportOtherDateSample,
  ImportRememberedSample,
  ImportResultSample,
  ImportSignSample,
  ImportSomeInOtherAccountSample,
  ImportTwoColumnsSample,
  ImportTwoColumnsSwappedSample,
  ImportTwoColumnsRememberedSample,
  ImportNothingReadableSample,
  ImportNothingReadableRememberedSample,
  ImportUnknownSample,
} from './import-samples';
import { reportViews } from './report-samples';
import { ACCOUNTS, AccountsSample, AFTER_DELETION, FirstRunSample, SettingsSample } from './samples';
import {
  AllCategorizedSample,
  AnyCardSample,
  BehindCategorySample,
  BehindGroupSample,
  GroupGoneSample,
  CardAccountSample,
  CardSample,
  CorrectedSample,
  EarlierRuleSample,
  EmptyAccountSample,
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
  'first-run-after-deletion': { path: AFTER_DELETION, view: <FirstRunSample /> },
  settings: { path: '/definicoes', view: <SettingsSample /> },
  'settings-readable': {
    path: '/definicoes',
    view: <SettingsSample storage={{ location: `C:\\Dados\\${'SEM_QUEBRAS_'.repeat(8)}`, folder_readable_by_others: true }} />,
  },
  'settings-refused': { path: '/definicoes', view: <SettingsSample mode="failing" /> },
  'settings-loading': { path: '/definicoes', view: <SettingsSample mode="loading" /> },
  'settings-failed': { path: '/definicoes', view: <SettingsSample mode="failed" /> },
  accounts: { path: '/contas', view: <AccountsSample accounts={ACCOUNTS} /> },
  'accounts-start': {
    path: '/contas',
    view: <AccountsSample accounts={ACCOUNTS.map((one) => ({ ...one, transaction_count: 0 })).slice(0, 2)} />,
  },
  'accounts-refused': { path: '/contas', view: <AccountsSample accounts={ACCOUNTS} mode="failing" /> },
  'accounts-loading': { path: '/contas', view: <AccountsSample accounts={ACCOUNTS} mode="loading" /> },
  'accounts-failed': { path: '/contas', view: <AccountsSample accounts={ACCOUNTS} mode="failed" /> },
  'import-file': { path: '/importar', view: <ImportFileSample /> },
  'import-columns': { path: '/importar', view: <ImportColumnsSample /> },
  'import-unknown': { path: '/importar', view: <ImportUnknownSample /> },
  'import-money-in': { path: '/importar', view: <ImportMoneyInSample /> },
  'import-remembered': { path: '/importar', view: <ImportRememberedSample /> },
  'import-layout-changed': { path: '/importar', view: <ImportLayoutChangedSample /> },
  'import-other-date': { path: '/importar', view: <ImportOtherDateSample /> },
  'import-other-account': { path: '/importar', view: <ImportOtherAccountSample /> },
  'import-other-account-remembered': { path: '/importar', view: <ImportOtherAccountRememberedSample /> },
  'import-some-in-other-account': { path: '/importar', view: <ImportSomeInOtherAccountSample /> },
  'import-sign': { path: '/importar', view: <ImportSignSample /> },
  'import-like-checking': { path: '/importar', view: <ImportLikeCheckingSample /> },
  'import-card': { path: '/importar', view: <ImportCardSample /> },
  'import-card-wrong-sign': { path: '/importar', view: <ImportCardWrongSample /> },
  'import-card-remembered': { path: '/importar', view: <ImportCardRememberedSample /> },
  'import-failed-elsewhere': {
    path: '/contas',
    view: (
      <ImportFailedElsewhereSample>
        <AccountsSample accounts={ACCOUNTS} />
      </ImportFailedElsewhereSample>
    ),
  },
  'import-nothing-new': { path: '/importar', view: <ImportNothingNewSample /> },
  'import-two-columns': { path: '/importar', view: <ImportTwoColumnsSample /> },
  'import-two-columns-swapped': { path: '/importar', view: <ImportTwoColumnsSwappedSample /> },
  'import-two-columns-remembered': { path: '/importar', view: <ImportTwoColumnsRememberedSample /> },
  'import-left-out': { path: '/importar', view: <ImportLeftOutSample /> },
  'import-nothing-readable': { path: '/importar', view: <ImportNothingReadableSample /> },
  'import-nothing-readable-remembered': { path: '/importar', view: <ImportNothingReadableRememberedSample /> },
  'import-result': { path: '/importar', view: <ImportResultSample /> },
  transactions: { path: '/movimentos', view: <MonthSample /> },
  'transactions-card': { path: '/movimentos', view: <CardSample /> },
  'transactions-card-account': { path: '/movimentos', view: <CardAccountSample /> },
  'transactions-empty-account': { path: '/movimentos', view: <EmptyAccountSample /> },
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
  'transactions-behind-category': { path: '/movimentos', view: <BehindCategorySample /> },
  'transactions-behind-group': { path: '/movimentos', view: <BehindGroupSample /> },
  'transactions-group-gone': { path: '/movimentos', view: <GroupGoneSample /> },
  'transactions-any-card': { path: '/movimentos', view: <AnyCardSample /> },
  ...undoViews,
  ...categoryViews,
  ...reportViews,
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
