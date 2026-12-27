import { useEffect, useState } from 'react';
import { BrowserRouter, Route, Routes, useNavigate } from 'react-router';
import { checkSession, onEmptied, onSessionLost, type SessionState } from './api/client';
import { takeTokenFromAddress } from './api/startup-token';
import { Shell } from './components/Shell';
import { AccountsScreen } from './screens/AccountsScreen';
import { CategoriesScreen } from './screens/CategoriesScreen';
import { FIRST_RUN_AGAIN, HOME_PATH } from './screens/deleted';
import { EvolutionScreen } from './screens/EvolutionScreen';
import { GROUP_PATH, GROUPS_PATH } from './screens/groups/address';
import { GroupScreen } from './screens/GroupScreen';
import { GroupsScreen } from './screens/GroupsScreen';
import { HistoryScreen } from './screens/HistoryScreen';
import { HomeScreen } from './screens/HomeScreen';
import { ImportScreen } from './screens/ImportScreen';
import { NotRespondingScreen } from './screens/NotRespondingScreen';
import { OpenFromStartScreen } from './screens/OpenFromStartScreen';
import { ReportScreen } from './screens/ReportScreen';
import { RulesScreen } from './screens/RulesScreen';
import { SettingsScreen } from './screens/SettingsScreen';
import { TransactionsScreen } from './screens/TransactionsScreen';

/** Everything was deleted in another window: nothing in sight here is there any more. */
function LeadToFirstRun() {
  const navigate = useNavigate();
  useEffect(
    () => onEmptied(() => void navigate(HOME_PATH, { replace: true, state: FIRST_RUN_AGAIN })),
    [navigate],
  );
  return null;
}

/** Decides, before any screen, whether this tab may talk to the application. */
export function App() {
  const [session, setSession] = useState<SessionState | 'checking'>('checking');

  useEffect(() => {
    let current = 0;
    async function boot() {
      const attempt = ++current;
      takeTokenFromAddress();
      const state = await checkSession();
      if (attempt === current) {
        setSession(state);
      }
    }
    void boot();
    // Opening the start-up address in a tab that already shows the product
    // changes only the fragment: the browser does not load the page again.
    function addressChanged() {
      if (window.location.hash !== '') {
        void boot();
      }
    }
    window.addEventListener('hashchange', addressChanged);
    const stopListening = onSessionLost(setSession);
    return () => {
      current = -1;
      stopListening();
      window.removeEventListener('hashchange', addressChanged);
    };
  }, []);

  switch (session) {
    case 'checking':
      return <main aria-busy={true} />;
    case 'refused':
      return <OpenFromStartScreen />;
    case 'unreachable':
      return <NotRespondingScreen />;
    case 'valid':
      return (
        // Without transitions what is chosen in a list whose choice is in the
        // address is shown at once. With them it goes back to the old one until
        // the screen is drawn, and each letter typed is one more visit.
        <BrowserRouter useTransitions={false}>
          <LeadToFirstRun />
          <Shell>
            <Routes>
              <Route path="/importar" element={<ImportScreen />} />
              <Route path="/movimentos" element={<TransactionsScreen />} />
              <Route path={GROUPS_PATH} element={<GroupsScreen />} />
              <Route path={GROUP_PATH} element={<GroupScreen />} />
              <Route path="/relatorio" element={<ReportScreen />} />
              <Route path="/evolucao" element={<EvolutionScreen />} />
              <Route path="/categorias" element={<CategoriesScreen />} />
              <Route path="/regras" element={<RulesScreen />} />
              <Route path="/contas" element={<AccountsScreen />} />
              <Route path="/historico" element={<HistoryScreen />} />
              <Route path="/definicoes" element={<SettingsScreen />} />
              <Route path="*" element={<HomeScreen />} />
            </Routes>
          </Shell>
        </BrowserRouter>
      );
  }
}
