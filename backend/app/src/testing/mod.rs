//! The one way to build the application in a test.
//!
//! Compiled only with the `test-support` feature. A test run never touches
//! the person's data (architecture section 6, F5): the helper takes a
//! temporary folder and refuses anything else.

pub mod statements;
pub mod workbooks;

use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use axum::Router;
use bank_classifier_core::importing::StatementReader;

use crate::importing::file_reader::reader_of;
use crate::platform::settings::{
    default_data_dir, Platform, Settings, StatementLimits, DATA_DIR_VARIABLE,
};
use crate::platform::store::Store;
use crate::platform::{Prepared, Window};

/// The application on a temporary folder. It holds the folder like a running
/// instance does; dropping it releases the lock and removes the session files.
pub struct TestApp {
    /// The whole application, as the executable serves it.
    pub router: Router,
    /// The start-up token, as written to `session.token`.
    pub token: String,
    /// The port obtained, as written to `session.address`.
    pub port: u16,
    pub data_dir: PathBuf,
    prepared: Prepared,
}

impl TestApp {
    /// The bound listener, for a test that serves the router itself.
    pub fn listener(&self) -> TcpListener {
        self.prepared.listener.try_clone().expect("the listener")
    }
}

/// Builds the application on `temporary_folder` and a free port, through the
/// same preparation as the executable.
pub fn start_in(temporary_folder: &Path) -> TestApp {
    start_with(temporary_folder, |_| Router::new())
}

/// The same, with routes that exist only in the test, built on the open store
/// and behind the same protection and log as the others.
pub fn start_with(temporary_folder: &Path, extra: impl FnOnce(&Store) -> Router) -> TestApp {
    start(temporary_folder, StatementLimits::default(), extra)
}

/// The same, with other limits for the statement files.
pub fn start_with_limits(temporary_folder: &Path, limits: StatementLimits) -> TestApp {
    start(temporary_folder, limits, |_| Router::new())
}

fn start(
    temporary_folder: &Path,
    statement_limits: StatementLimits,
    extra: impl FnOnce(&Store) -> Router,
) -> TestApp {
    assert_temporary(temporary_folder);
    let settings = Settings {
        port: None,
        data_dir: temporary_folder.to_path_buf(),
        is_default_folder: false,
        statement_limits,
    };
    let prepared = crate::platform::prepare(&settings, false, extra)
        .unwrap_or_else(|refusal| panic!("the test application did not start: {refusal:?}"));
    TestApp {
        router: prepared.router.clone(),
        token: prepared.token.expose().to_string(),
        port: prepared.port,
        data_dir: settings.data_dir,
        prepared,
    }
}

/// Runs the whole process, signals and exit code included, with routes that
/// exist only in the test. For a child process: it reads the environment.
pub fn run_process_with(extra: impl FnOnce(&Store) -> Router) -> ExitCode {
    assert_temporary_data_folder();
    crate::platform::run_with(Window::of_this_system(), extra)
}

/// The folder the test set, or the default one of a home folder that is itself
/// temporary (SP-014/TC-4).
fn assert_temporary_data_folder() {
    match std::env::var_os(DATA_DIR_VARIABLE) {
        Some(folder) => assert_temporary(Path::new(&folder)),
        None => {
            let default = default_data_dir(Platform::current(), |name| std::env::var(name).ok());
            assert!(
                default.is_some_and(|folder| folder.starts_with(std::env::temp_dir())),
                "a test sets the data folder or a temporary home folder"
            );
        }
    }
}

/// The same, as if the process ran on `platform`. `run` gets the command that
/// opens a page, instead of the system.
pub fn run_process_on(platform: Platform, run: fn(Command) -> io::Result<()>) -> ExitCode {
    assert_temporary_data_folder();
    crate::platform::run_with(Window { platform, run }, |_| Router::new())
}

/// Panics unless `folder` is inside the system's temporary folder and is not
/// the default per-user data folder.
pub fn assert_temporary(folder: &Path) {
    let default = default_data_dir(Platform::current(), |name| std::env::var(name).ok());
    assert!(
        default.as_deref() != Some(folder),
        "a test must never run on the default data folder"
    );
    assert!(
        folder.starts_with(std::env::temp_dir()),
        "a test must run on a folder inside the temporary folder"
    );
}

/// The lines with content of a statement file, each with its line number, as
/// the reader of the product gives them, a text cut at each `;`.
pub fn read_lines(file: &[u8]) -> Option<Vec<(u32, Vec<String>)>> {
    let reader = reader_of(file, StatementLimits::default());
    let lines = reader.read(file).ok()?.next()?.ok()?;
    Some(
        lines
            .into_iter()
            .map(|line| (line.number, line.fields))
            .collect(),
    )
}

/// A port nothing is listening on right now, for a test that fixes the port.
pub fn free_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .expect("a free loopback port")
}
