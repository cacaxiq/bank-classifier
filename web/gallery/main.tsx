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
  FailedPageSample,
  LoadingSample,
  MonthSample,
  NoTransactionsSample,
  UncategorizedSample,
  YearSample,
} from './transactions-samples';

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
