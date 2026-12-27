// Development only: `vite build` starts from web/index.html and never gets here.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { MemoryRouter } from 'react-router';
import '../src/styles.css';
import { Components } from './Components';
import './gallery.css';
import { AccountsSample, FirstRunSample, TransactionsSample } from './samples';

const views = {
  components: { path: '/', view: <Components /> },
  'first-run': { path: '/', view: <FirstRunSample /> },
  accounts: { path: '/', view: <AccountsSample /> },
  transactions: { path: '/movimentos', view: <TransactionsSample /> },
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
