import { createContext, useCallback, useContext, useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { Link, NavLink, useLocation, useNavigationType } from 'react-router';
import { onImportFailed } from '../api/client';
import { messages } from '../messages';
import { Brand } from './Brand';
import { Button } from './Button';
import { FilledText } from './FilledText';
import { Icon } from './Icon';
import { Message } from './Message';
import { watchPresses } from './presses';
import { navigation as wholeNavigation, type NavigationGroup } from './navigation';

const FocusMain = createContext<() => void>(() => {});

/**
 * For a screen that gives its place to another without a change of address:
 * moves the focus to the main region, as a change of address does.
 */
export function useFocusMain(): () => void {
  return useContext(FocusMain);
}

/**
 * The frame of the application: skip link, name, navigation and the main
 * region. Before the first screen exists there is no navigation to show, and
 * the frame is only the name above the content.
 */
export function Shell({
  navigation = wholeNavigation,
  children,
}: {
  navigation?: readonly NavigationGroup[];
  children: ReactNode;
}) {
  const main = useRef<HTMLElement>(null);
  const focusMain = useCallback(() => main.current?.focus(), []);
  const navId = useId();
  const { pathname, key: visit } = useLocation();
  const [shownVisit, setShownVisit] = useState(visit);
  const [open, setOpen] = useState(false);

  // Also when the link pressed is the one of the screen already shown.
  if (shownVisit !== visit) {
    setShownVisit(visit);
    setOpen(false);
  }

  // A new screen starts at its beginning, also for the keyboard. Going back, the
  // browser gives her the place where she was.
  const wentBack = useNavigationType() === 'POP';
  const previousPath = useRef(pathname);
  useEffect(() => {
    if (previousPath.current !== pathname) {
      previousPath.current = pathname;
      main.current?.focus({ preventScroll: true });
      if (!wentBack) {
        document.documentElement.scrollTop = 0;
      }
    }
  }, [pathname, wentBack]);

  useEffect(watchPresses, []);

  const groups = navigation
    .map(({ label, entries }) => ({ label, entries: entries.filter(({ ready }) => ready) }))
    .filter(({ entries }) => entries.length > 0);

  return (
    <div className={groups.length > 0 ? 'shell shell--nav' : 'shell'}>
      <a
        className="skip-link"
        href="#conteudo"
        onClick={(event) => {
          // The fragment of the address is reserved for the start-up token.
          event.preventDefault();
          focusMain();
        }}
      >
        {messages.shell.skip}
      </a>
      <header className="shell__bar">
        <Link to="/" className="brand">
          <Brand />
        </Link>
        {groups.length > 0 && (
          <>
            <div className="shell__menu">
              <Button
                icon={open ? 'close' : 'menu'}
                aria-expanded={open}
                aria-controls={navId}
                onClick={() => setOpen(!open)}
              >
                {messages.shell.menu}
              </Button>
            </div>
            <nav
              id={navId}
              className={open ? 'nav' : 'nav nav--closed'}
              aria-label={messages.shell.navigation}
            >
              {groups.map(({ label, entries }, index) => (
                <div className="nav__group" key={label}>
                  <p className="nav__label" id={`${navId}-${index}`}>
                    {label}
                  </p>
                  <ul aria-labelledby={`${navId}-${index}`}>
                    {entries.map(({ path, label: name, icon }) => (
                      <li key={path}>
                        <NavLink className="nav__link" to={path}>
                          <Icon name={icon} />
                          {name}
                        </NavLink>
                      </li>
                    ))}
                  </ul>
                </div>
              ))}
            </nav>
          </>
        )}
      </header>
      <main className="shell__main" id="conteudo" ref={main} tabIndex={-1}>
        <FocusMain value={focusMain}>
          <FailedImports focusMain={focusMain} />
          {children}
        </FocusMain>
      </main>
    </div>
  );
}

/** Imports that failed after she went on to another screen: each stays until she closes it. */
function FailedImports({ focusMain }: { focusMain: () => void }) {
  const [failed, setFailed] = useState<readonly { fileName: string }[]>([]);
  useEffect(() => onImportFailed((fileName) => setFailed((others) => [...others, { fileName }])), []);
  if (failed.length === 0) {
    return null;
  }
  return (
    <div className="failed-imports">
      {failed.map((one, index) => (
        <Message
          key={index}
          kind="danger"
          onClose={() => {
            // The button pressed is about to go away.
            focusMain();
            setFailed((all) => all.filter((other) => other !== one));
          }}
        >
          <p>
            <FilledText text={messages.shell.importFailed} values={{ file: <bdi>{one.fileName}</bdi> }} />
          </p>
        </Message>
      ))}
    </div>
  );
}
