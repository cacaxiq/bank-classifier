import { useEffect, useState } from 'react';
import { BrowserRouter, Route, Routes } from 'react-router';
import { checkSession, onSessionLost, type SessionState } from './api/client';
import { takeTokenFromAddress } from './api/startup-token';
import { Shell } from './components/Shell';
import { AccountsScreen } from './screens/AccountsScreen';
import { EvolutionScreen } from './screens/EvolutionScreen';
import { HistoryScreen } from './screens/HistoryScreen';
import { HomeScreen } from './screens/HomeScreen';
import { ImportScreen } from './screens/ImportScreen';
import { NotRespondingScreen } from './screens/NotRespondingScreen';
import { OpenFromStartScreen } from './screens/OpenFromStartScreen';
import { ReportScreen } from './screens/ReportScreen';
import { RulesScreen } from './screens/RulesScreen';
import { TransactionsScreen } from './screens/TransactionsScreen';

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
        <BrowserRouter>
          <Shell>
            <Routes>
              <Route path="/importar" element={<ImportScreen />} />
              <Route path="/movimentos" element={<TransactionsScreen />} />
              <Route path="/relatorio" element={<ReportScreen />} />
              <Route path="/evolucao" element={<EvolutionScreen />} />
              <Route path="/regras" element={<RulesScreen />} />
              <Route path="/contas" element={<AccountsScreen />} />
              <Route path="/historico" element={<HistoryScreen />} />
              <Route path="*" element={<HomeScreen />} />
            </Routes>
          </Shell>
        </BrowserRouter>
      );
  }
}
