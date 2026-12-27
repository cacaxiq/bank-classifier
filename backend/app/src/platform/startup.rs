//! Start-up and shutdown of the process (SP-002, Behaviors 1a and 1b; SP-017).

use std::fs::File;
use std::future::IntoFuture;
use std::io::{self, IsTerminal};
use std::net::{SocketAddr, TcpListener};
use std::pin::pin;
use std::process::ExitCode;

use axum::Router;
use bank_classifier_core::categorization::LoadStartingDataError;
use bank_classifier_core::ports::StoreFailure;
use uuid::Uuid;

use super::application::Application;
use super::logging::{self, Cause, Destination, Event, Field, LogFile, LOG_FILE_LIMIT};
use super::migrations::{MigrationError, MIGRATIONS};
use super::protection::Guard;
use super::refusal_text::{code_line, refusal_text, WAITING};
use super::session::{self, SessionFiles};
use super::settings::{Settings, LISTEN_ADDRESS};
use super::stop::{StopSignals, OTHER_STOP_LIMIT, STOP_DEADLINE};
use super::store::Store;
use super::token::StartupToken;
use super::window::{self, Window};
use super::{files, http};
use crate::categorization::starting_data;

/// The log of a program that runs in a window, in the data folder.
const LOG_FILE_NAME: &str = "bank-classifier.log";

/// The first of the ports that no system gives to a known service; the last
/// one is the last there is.
const FIRST_RANDOM_PORT: u16 = 49_152;
/// How many ports that are taken or reserved are met before the system is
/// asked for one.
const PORT_ATTEMPTS: usize = 50;

/// Why the process does not start, for the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub cause: Cause,
    /// The migration that failed, when that is the cause.
    pub migration: Option<u32>,
    /// What the store answered, when an update of it failed.
    pub failure: Option<StoreFailure>,
}

impl Refusal {
    fn fields(&self) -> Vec<Field> {
        let mut fields = vec![Field::Cause(self.cause)];
        fields.extend(self.migration.map(Field::Migration));
        fields.extend(self.failure.map(Field::Failure));
        fields
    }
}

impl From<Cause> for Refusal {
    fn from(cause: Cause) -> Self {
        Refusal {
            cause,
            migration: None,
            failure: None,
        }
    }
}

impl From<MigrationError> for Refusal {
    fn from(error: MigrationError) -> Self {
        match error {
            MigrationError::Store(failure) => Cause::from(failure).into(),
            MigrationError::Damaged => Cause::StoreDamaged.into(),
            MigrationError::JournalUncertain => Cause::JournalUncertain.into(),
            MigrationError::NewerStore => Cause::StoreNewerThanProgram.into(),
            MigrationError::Copy(failure) => Refusal {
                cause: Cause::MigrationCopyFailed,
                migration: None,
                failure: Some(failure),
            },
            MigrationError::Migration { version, failure } => Refusal {
                cause: Cause::MigrationFailed,
                migration: Some(version),
                failure: Some(failure),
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
/// is held. `in_window` sends the log to its file.
pub(crate) fn prepare(
    settings: &Settings,
    in_window: bool,
    extra: impl FnOnce(&Store) -> Router,
) -> Result<Prepared, Refusal> {
    let data_dir = settings.data_dir.as_path();

    // 2. The data folder, and who can use it.
    files::create_owner_only_folder(data_dir).map_err(|_| Cause::DataFolderUnavailable)?;
    if settings.is_default_folder {
        // What is still open afterwards is reported, like any other folder.
        let _ = files::take_back_folder(data_dir);
    }
    if files::open_to_others(data_dir).map_err(|_| Cause::DataFolderUnavailable)? {
        logging::log(
            Event::Warning,
            &[Field::Cause(Cause::DataFolderReadableByOthers)],
        );
    }

    // 3. One instance per data folder.
    let instance_lock = if in_window {
        session::lock_when_free(data_dir, OTHER_STOP_LIMIT, || window::show(WAITING))?
    } else {
        session::lock_instance(data_dir)?
    };
    if in_window {
        // Without the file there is no log, and nowhere to say so; what stops
        // the start is shown in the window all the same.
        if let Ok(file) = LogFile::replace(&data_dir.join(LOG_FILE_NAME), LOG_FILE_LIMIT) {
            logging::write_to(Destination::File(file));
        }
    }

    // 4. Session files left by a crash.
    session::remove_left_behind(data_dir)?;

    // 5. The port: the one set, or a free one nobody can guess.
    let bind = |port| TcpListener::bind(SocketAddr::from((LISTEN_ADDRESS, port)));
    let listener = match settings.port {
        Some(port) => bind(port),
        None => on_a_random_port(random_port, bind),
    }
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

/// Tries ports from `random` until `bind` gets one; after too many that are
/// taken or reserved, the one the system chooses.
fn on_a_random_port<T>(
    mut random: impl FnMut() -> u16,
    mut bind: impl FnMut(u16) -> io::Result<T>,
) -> io::Result<T> {
    for _ in 0..PORT_ATTEMPTS {
        if let Ok(bound) = bind(random()) {
            return Ok(bound);
        }
    }
    bind(0)
}

/// From the random source of the token. The ports are a power of two, so each
/// is as likely as the others.
fn random_port() -> u16 {
    let bytes = Uuid::new_v4().into_bytes();
    let count = u16::MAX - FIRST_RANDOM_PORT + 1;
    FIRST_RANDOM_PORT + u16::from_be_bytes([bytes[0], bytes[1]]) % count
}

/// Runs the process until it is asked to stop. Every refusal is logged with
/// its code, explained in the window and ends with a non-zero exit code.
pub fn run() -> ExitCode {
    run_with(Window::of_this_system(), no_extra_routes)
}

/// `run` with routes, and with a system, that exist only in tests.
///
/// The product is in a window when its output is a terminal. Captured, it
/// writes the lines of the log there and nothing else (SP-017).
pub(crate) fn run_with(window: Window, extra: impl FnOnce(&Store) -> Router) -> ExitCode {
    let window = io::stdout().is_terminal().then_some(window);
    if window.is_some() {
        logging::write_to(Destination::Nowhere);
    }
    logging::install_panic_hook();
    match start(window.as_ref(), extra) {
        Ok(()) => ExitCode::SUCCESS,
        Err(refusal) => {
            logging::log(Event::StartRefused, &refusal.fields());
            if let Some(window) = &window {
                explain(refusal, window);
            }
            ExitCode::from(2)
        }
    }
}

/// Says in the window why the product did not start.
fn explain(refusal: Refusal, window: &Window) {
    // Read again: the refusal may be about them.
    let settings = Settings::from_environment().ok();
    match &settings {
        Some(settings) if refusal.cause == Cause::AlreadyRunning => {
            window::opened_again(&settings.data_dir, window);
        }
        settings => {
            window::show(&refusal_text(refusal.cause, settings.as_ref()));
            window::show(&code_line(refusal.cause, refusal.migration));
            window.wait_for_enter();
        }
    }
}

fn start(window: Option<&Window>, extra: impl FnOnce(&Store) -> Router) -> Result<(), Refusal> {
    let settings = Settings::from_environment().map_err(|error| error.cause())?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|_| Cause::ServerFailed)?;
    // Listened to from here on, so a stop asked for during the start-up
    // still removes the session files.
    let signals = {
        let _inside = runtime.enter();
        StopSignals::listen(window.is_some()).map_err(|_| Cause::ServerFailed)?
    };
    let prepared = prepare(&settings, window.is_some(), extra)?;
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
        if let Some(window) = window {
            // A browser that is faster than the first answer waits for it: the
            // port is already listened to.
            let opened = window.open_page(&settings.data_dir);
            let origin = session::origin(prepared.port);
            let address = session::address_to_open(&origin, prepared.token.expose());
            window::show(&window::started_text(opened, &address));
        }
        serve(listener, prepared.router, prepared.session_files, signals).await
    });
    // Closes what is still open and does not wait for blocking threads, which
    // dropping the runtime would do.
    runtime.shutdown_background();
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
/// open connections until the deadline or a second signal. The session files go
/// before that, so that a program opened meanwhile finds no dead address.
async fn serve(
    listener: tokio::net::TcpListener,
    router: Router,
    session_files: SessionFiles,
    mut signals: StopSignals,
) -> Result<Ended, Cause> {
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let server = axum::serve(listener, router).with_graceful_shutdown(async {
        let _ = stopped.await;
    });
    let mut server = pin!(server.into_future());
    tokio::select! {
        _ = &mut server => return Err(Cause::ServerFailed),
        () = signals.first() => {}
    }
    drop(session_files);
    let _ = stop.send(());
    tokio::select! {
        biased;
        _ = &mut server => Ok(Ended::Finished),
        () = signals.again() => Ok(Ended::CutOff),
        () = tokio::time::sleep(STOP_DEADLINE) => Ok(Ended::CutOff),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // SP-017/TC-6
    #[test]
    fn sp017_tc6_random_ports_are_all_in_the_free_range_and_scattered() {
        let ports: Vec<u16> = (0..2_000).map(|_| random_port()).collect();
        assert!(ports.iter().all(|port| *port >= FIRST_RANDOM_PORT));
        // Every part of the range is met.
        for part in 0..16 {
            let start = FIRST_RANDOM_PORT + part * 1_024;
            let met = ports
                .iter()
                .any(|port| (start..=start + 1_023).contains(port));
            assert!(met, "none from {start}");
        }
    }

    // SP-017/TC-6
    #[test]
    fn sp017_tc6_a_port_that_is_taken_is_followed_by_another() {
        let taken = TcpListener::bind((LISTEN_ADDRESS, 0)).unwrap();
        let taken_port = taken.local_addr().unwrap().port();
        let mut asked = 0;
        let random = || {
            asked += 1;
            if asked < 4 {
                taken_port
            } else {
                random_port()
            }
        };
        let bound = on_a_random_port(random, |port| TcpListener::bind((LISTEN_ADDRESS, port)));
        let port = bound.unwrap().local_addr().unwrap().port();
        assert!(port >= FIRST_RANDOM_PORT && port != taken_port);
        assert!(asked >= 4);
    }

    // SP-017/TC-6
    #[test]
    fn sp017_tc6_after_fifty_the_system_chooses() {
        let mut tried = Vec::new();
        let only_the_system = on_a_random_port(random_port, |port| {
            tried.push(port);
            match port {
                0 => Ok(port),
                _ => Err(io::ErrorKind::PermissionDenied.into()),
            }
        });
        assert_eq!(only_the_system.unwrap(), 0);
        assert_eq!(tried.len(), 51);
        assert_eq!(tried.iter().filter(|port| **port == 0).count(), 1);
        let none: io::Result<()> =
            on_a_random_port(random_port, |_| Err(io::ErrorKind::AddrInUse.into()));
        assert!(none.is_err());
    }
}
