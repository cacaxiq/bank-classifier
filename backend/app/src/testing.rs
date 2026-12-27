//! The one way to build the application in a test.
//!
//! Compiled only with the `test-support` feature. A test run never touches
//! the person's data (architecture section 6, F5): the helper takes a
//! temporary folder and refuses anything else.

use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};

use axum::Router;

use crate::platform::settings::{default_data_dir, Platform, Settings};

pub struct TestApp {
    /// The whole application, as the executable serves it.
    pub router: Router,
    /// The start-up token, as written to `session.token`.
    pub token: String,
    pub port: u16,
    pub data_dir: PathBuf,
}

/// Builds the application on `temporary_folder` and `port`, through the same
/// preparation as the executable (data folder, token, token file).
pub fn start_in(temporary_folder: &Path, port: u16) -> TestApp {
    assert_temporary(temporary_folder);
    let settings = Settings {
        address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        port,
        data_dir: temporary_folder.to_path_buf(),
    };
    let prepared = crate::platform::prepare(&settings)
        .unwrap_or_else(|cause| panic!("the test application did not start: {}", cause.code()));
    TestApp {
        router: prepared.router,
        token: prepared.token.expose().to_string(),
        port,
        data_dir: settings.data_dir,
    }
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

/// A port nothing is listening on right now.
pub fn free_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .expect("a free loopback port")
}
