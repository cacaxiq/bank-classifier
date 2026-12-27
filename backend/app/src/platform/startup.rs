//! Start-up and shutdown of the process (SP-002, Behaviors 1a and 1b).

use std::fs::File;
use std::future::IntoFuture;
use std::io::{self, IsTerminal, Write};
use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::pin::pin;
use std::process::ExitCode;
use std::time::Duration;

use axum::Router;
use bank_classifier_core::categorization::LoadStartingDataError;

use super::application::Application;
use super::logging::{self, Cause, Event, Field};
use super::migrations::{MigrationError, MIGRATIONS};
use super::protection::Guard;
use super::session::{self, SessionFiles};
use super::settings::{Settings, LISTEN_ADDRESS};
use super::store::Store;
use super::token::StartupToken;
use super::{files, http};
use crate::categorization::starting_data;

/// How long the requests in progress get after the first stop signal.
const STOP_DEADLINE: Duration = Duration::from_secs(5);

/// Why the process does not start, for the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub cause: Cause,
    /// The migration that failed, when that is the cause.
    pub migration: Option<u32>,
}

impl From<Cause> for Refusal {
    fn from(cause: Cause) -> Self {
        Refusal {
            cause,
            migration: None,
        }
    }
}

impl From<MigrationError> for Refusal {
    fn from(error: MigrationError) -> Self {
        match error {
            MigrationError::Store(failure) => Cause::from(failure).into(),
            MigrationError::Migration(version) => Refusal {
                cause: Cause::MigrationFailed,
                migration: Some(version),
            },
        }
    }
}

impl From<LoadStartingDataError> for Refusal {
    fn from(error: LoadStartingDataError) -> Self {
        match error {
            LoadStartingDataError::Data(_) => Cause::StartingDataInvalid.into(),
            LoadStartingDataError::Store(failure) => Cause::from(failure).into(),
        }
    }
}

/// The product has no route besides its own; tests add theirs.
fn no_extra_routes(_: &Store) -> Router {
    Router::new()
}

/// The application ready to answer: steps 2 to 7 of the start-up done.
pub(crate) struct Prepared {
    pub router: Router,
    pub listener: TcpListener,
    pub port: u16,
    pub token: StartupToken,
    pub session_files: SessionFiles,
    /// Held for as long as this instance owns the data folder.
    pub instance_lock: File,
}

/// Steps 2 to 7, in the order of SP-002 Behavior 1a. A failure leaves no
/// session file, and nothing of a running instance is touched before the lock
/// is held.
pub(crate) fn prepare(
    settings: &Settings,
    extra: impl FnOnce(&Store) -> Router,
) -> Result<Prepared, Refusal> {
    let data_dir = settings.data_dir.as_path();

    // 2. The data folder, and who can use it.
    files::create_owner_only_folder(data_dir).map_err(|_| Cause::DataFolderUnavailable)?;
    if files::open_to_others(data_dir).map_err(|_| Cause::DataFolderUnavailable)? {
        logging::log(
            Event::Warning,
            &[Field::Cause(Cause::DataFolderReadableByOthers)],
        );
    }

    // 3. One instance per data folder.
    let instance_lock = session::lock_instance(data_dir)?;

    // 4. Session files left by a crash.
    session::remove_left_behind(data_dir)?;

    // 5. The port: the one set, or a free one chosen by the system.
    let listener = TcpListener::bind(SocketAddr::from((
        LISTEN_ADDRESS,
        settings.port.unwrap_or(0),
    )))
    .map_err(|_| Cause::PortUnavailable)?;
    let port = listener
        .local_addr()
        .map_err(|_| Cause::PortUnavailable)?
        .port();

    // 6. The store, its migrations, and the starting data of a new owner.
    let application = Application::new(
        Store::open(data_dir, MIGRATIONS)?,
        settings.statement_limits,
    );
    starting_data::load(&application)?;

    // 7. The token, the protection with the port obtained, the session files.
    let token = StartupToken::generate();
    let extra = extra(&application.store);
    let router = http::router(
        Guard::new(
            port,
            token.clone(),
            settings.statement_limits.request_bytes(),
        ),
        application,
        extra,
    );
    let session_files = SessionFiles::write(data_dir, port, token.clone())?;
    Ok(Prepared {
        router,
        listener,
        port,
        token,
        session_files,
        instance_lock,
    })
}

/// Runs the process until it is asked to stop. Every refusal is logged with
/// its code and ends with a non-zero exit code.
pub fn run() -> ExitCode {
    run_with(no_extra_routes)
}

/// `run` with routes that exist only in tests.
pub(crate) fn run_with(extra: impl FnOnce(&Store) -> Router) -> ExitCode {
    logging::install_panic_hook();
    match start(extra) {
        Ok(()) => ExitCode::SUCCESS,
        Err(refusal) => {
            let mut fields = vec![Field::Cause(refusal.cause)];
            fields.extend(refusal.migration.map(Field::Migration));
            logging::log(Event::StartRefused, &fields);
            if refusal.cause == Cause::AlreadyRunning {
                // The settings were valid, or the lock would not have been tried.
                if let Ok(settings) = Settings::from_environment() {
                    show_in_terminal(&already_running_text(&settings.data_dir));
                }
            }
            ExitCode::from(2)
        }
    }
}

fn start(extra: impl FnOnce(&Store) -> Router) -> Result<(), Refusal> {
    let settings = Settings::from_environment().map_err(|error| error.cause())?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|_| Cause::ServerFailed)?;
    // Listened to from here on, so a stop asked for during the start-up
    // still removes the session files.
    let signals = {
        let _inside = runtime.enter();
        StopSignals::listen().map_err(|_| Cause::ServerFailed)?
    };
    let prepared = prepare(&settings, extra)?;
    // Never closed by us: the lock lasts until the process ends.
    std::mem::forget(prepared.instance_lock);

    let ended = runtime.block_on(async {
        prepared
            .listener
            .set_nonblocking(true)
            .map_err(|_| Cause::ServerFailed)?;
        let listener = tokio::net::TcpListener::from_std(prepared.listener)
            .map_err(|_| Cause::ServerFailed)?;
        logging::log(Event::AppStarted, &[Field::Port(prepared.port)]);
        show_in_terminal(&started_text(prepared.port, &prepared.token));
        serve(listener, prepared.router, signals).await
    });
    // Closes what is still open and does not wait for blocking threads, which
    // dropping the runtime would do.
    runtime.shutdown_background();
    drop(prepared.session_files);
    match ended? {
        Ended::Finished => logging::log(Event::AppStopped, &[]),
        Ended::CutOff => logging::log(
            Event::AppStopped,
            &[Field::Cause(Cause::StopDeadlineReached)],
        ),
    }
    Ok(())
}

/// How the requests in progress ended when the process was asked to stop.
#[derive(Debug, PartialEq, Eq)]
enum Ended {
    Finished,
    CutOff,
}

/// Answers until the first signal; then accepts nothing new and gives the
/// open connections until the deadline or a second signal.
async fn serve(
    listener: tokio::net::TcpListener,
    router: Router,
    mut signals: StopSignals,
) -> Result<Ended, Cause> {
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let server = axum::serve(listener, router).with_graceful_shutdown(async {
        let _ = stopped.await;
    });
    let mut server = pin!(server.into_future());
    tokio::select! {
        _ = &mut server => return Err(Cause::ServerFailed),
        () = signals.next() => {}
    }
    let _ = stop.send(());
    tokio::select! {
        biased;
        _ = &mut server => Ok(Ended::Finished),
        () = signals.next() => Ok(Ended::CutOff),
        () = tokio::time::sleep(STOP_DEADLINE) => Ok(Ended::CutOff),
    }
}

/// The ways the person or the system asks the process to stop.
struct StopSignals {
    #[cfg(unix)]
    interrupt: tokio::signal::unix::Signal,
    #[cfg(unix)]
    terminate: tokio::signal::unix::Signal,
    #[cfg(windows)]
    interrupt: tokio::signal::windows::CtrlC,
}

impl StopSignals {
    #[cfg(unix)]
    fn listen() -> io::Result<Self> {
        use tokio::signal::unix::{signal, SignalKind};
        Ok(StopSignals {
            interrupt: signal(SignalKind::interrupt())?,
            terminate: signal(SignalKind::terminate())?,
        })
    }

    #[cfg(windows)]
    fn listen() -> io::Result<Self> {
        Ok(StopSignals {
            interrupt: tokio::signal::windows::ctrl_c()?,
        })
    }

    async fn next(&mut self) {
        #[cfg(unix)]
        tokio::select! {
            _ = self.interrupt.recv() => {}
            _ = self.terminate.recv() => {}
        }
        #[cfg(windows)]
        self.interrupt.recv().await;
    }
}

/// Straight to the terminal the product was started from, never through the
/// log, and nowhere when the output is captured: the text holds the token.
fn show_in_terminal(text: &str) {
    if io::stdout().is_terminal() {
        let _ = io::stdout().lock().write_all(text.as_bytes());
    }
}

fn started_text(port: u16, token: &StartupToken) -> String {
    let address = session::address_to_open(&session::origin(port), token.expose());
    format!("Abra este endereço no navegador para usar o Classificador Bancário:\n{address}\n")
}

/// What a second start says. The address is shown only when both session
/// files are there and nobody else could have written them.
fn already_running_text(data_dir: &Path) -> String {
    const RUNNING: &str = "O Classificador Bancário já está a correr.";
    let trusted = matches!(files::open_to_others(data_dir), Ok(false));
    match session::running_address(data_dir).filter(|_| trusted) {
        Some(address) => format!("{RUNNING} Abra este endereço no navegador:\n{address}\n"),
        None => format!("{RUNNING}\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_terminal_shows_the_address_with_the_token_in_the_fragment() {
        let token = StartupToken::generate();
        assert_eq!(
            started_text(4321, &token),
            format!(
                "Abra este endereço no navegador para usar o Classificador Bancário:\n\
                 http://127.0.0.1:4321/#token={}\n",
                token.expose()
            )
        );
    }

    #[test]
    fn a_second_start_shows_the_address_of_the_running_instance() {
        let folder = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        let set_mode = |mode| {
            use std::os::unix::fs::PermissionsExt;
            let permissions = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(folder.path(), permissions).unwrap();
        };
        #[cfg(unix)]
        set_mode(0o700);
        let only_the_sentence = "O Classificador Bancário já está a correr.\n";
        assert_eq!(already_running_text(folder.path()), only_the_sentence);

        let token = StartupToken::generate();
        let _files = SessionFiles::write(folder.path(), 4321, token.clone()).unwrap();
        assert_eq!(
            already_running_text(folder.path()),
            format!(
                "O Classificador Bancário já está a correr. Abra este endereço no navegador:\n\
                 http://127.0.0.1:4321/#token={}\n",
                token.expose()
            )
        );

        #[cfg(unix)]
        for mode in [0o704, 0o702, 0o740, 0o720] {
            set_mode(mode);
            assert_eq!(already_running_text(folder.path()), only_the_sentence);
        }
    }
}
