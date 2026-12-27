//! Start-up and shutdown of the process (SP-001, Behavior 3).

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use axum::Router;

use super::http;
use super::logging::{self, Cause, Event, Field};
use super::protection::Guard;
use super::settings::Settings;
use super::token::StartupToken;

pub const TOKEN_FILE_NAME: &str = "session.token";

/// The application ready to listen: data folder created, token generated and
/// written to its file.
pub(crate) struct Prepared {
    pub router: Router,
    pub token: StartupToken,
    pub token_file: PathBuf,
}

pub(crate) fn prepare(settings: &Settings) -> Result<Prepared, Cause> {
    create_owner_only_folder(&settings.data_dir).map_err(|_| Cause::DataFolderUnavailable)?;
    let token = StartupToken::generate();
    let token_file = settings.data_dir.join(TOKEN_FILE_NAME);
    write_owner_only_file(&token_file, token.expose()).map_err(|_| Cause::TokenFileUnavailable)?;
    let router = http::router(Guard::new(settings.port, token.clone()));
    Ok(Prepared {
        router,
        token,
        token_file,
    })
}

/// Runs the process until it is asked to stop. Every refusal is logged with
/// its code and ends with a non-zero exit code.
pub fn run() -> ExitCode {
    logging::install_panic_hook();
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(cause) => {
            logging::log(Event::StartRefused, &[Field::Cause(cause)]);
            ExitCode::from(2)
        }
    }
}

fn start() -> Result<(), Cause> {
    let settings = Settings::from_environment().map_err(|error| error.cause())?;
    let prepared = prepare(&settings)?;
    let token_file = prepared.token_file.clone();
    let outcome = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|_| Cause::ServerFailed)
        .and_then(|runtime| runtime.block_on(serve(&settings, prepared)));
    // The token is useless once the process stops; do not leave it behind.
    let _ = fs::remove_file(token_file);
    outcome
}

async fn serve(settings: &Settings, prepared: Prepared) -> Result<(), Cause> {
    let listener = tokio::net::TcpListener::bind(SocketAddr::new(settings.address, settings.port))
        .await
        .map_err(|_| Cause::PortUnavailable)?;
    logging::log(Event::AppStarted, &[Field::Port(settings.port)]);
    if io::stdout().is_terminal() {
        // Straight to the terminal, never through the log.
        let lines = terminal_lines(settings.address, settings.port, &prepared.token);
        let _ = io::stdout().lock().write_all(lines.as_bytes());
    }
    axum::serve(listener, prepared.router)
        .with_graceful_shutdown(stop_requested())
        .await
        .map_err(|_| Cause::ServerFailed)?;
    logging::log(Event::AppStopped, &[]);
    Ok(())
}

/// What the person sees in the terminal the product was started from.
fn terminal_lines(address: IpAddr, port: u16, token: &StartupToken) -> String {
    let host = if address.is_ipv4() {
        "127.0.0.1"
    } else {
        "localhost"
    };
    format!(
        "Abra este endereço no navegador para usar o Classificador Bancário:\nhttp://{host}:{port}/#token={}\n",
        token.expose()
    )
}

async fn stop_requested() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = terminate.recv() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// Creates the data folder for the owner only. An existing folder is left as
/// it is: it may be one the person chose.
fn create_owner_only_folder(folder: &Path) -> io::Result<()> {
    if folder.is_dir() {
        return Ok(());
    }
    if let Some(parent) = folder.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(folder)
}

/// Replaces the file, creating the new one readable by the owner only from
/// the start, so the content is never readable by others.
fn write_owner_only_file(file: &Path, content: &str) -> io::Result<()> {
    match fs::remove_file(file) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(file)?.write_all(content.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr};

    #[test]
    fn the_terminal_shows_the_address_with_the_token_in_the_fragment() {
        let token = StartupToken::generate();
        let lines = terminal_lines(IpAddr::V4(Ipv4Addr::LOCALHOST), 8765, &token);
        assert!(lines.contains(&format!(
            "http://127.0.0.1:8765/#token={}\n",
            token.expose()
        )));
        assert!(lines.starts_with("Abra este endereço no navegador"));
        assert!(!lines.contains('?'));
    }

    #[test]
    fn an_ipv6_loopback_is_shown_by_a_name_the_host_check_accepts() {
        let token = StartupToken::generate();
        let lines = terminal_lines(IpAddr::V6(Ipv6Addr::LOCALHOST), 9000, &token);
        assert!(lines.contains("http://localhost:9000/#token="));
    }
}
