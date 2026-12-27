//! What a running instance keeps in the data folder: the lock that allows one
//! instance per folder and the two session files that tell the owner how to
//! reach it (ADR 0010, ADR 0015).

use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use super::files::{owner_only_options, remove_if_present, write_owner_only_file};
use super::logging::{self, Cause, Event, Field};
use super::settings::LISTEN_ADDRESS;
use super::token::StartupToken;

pub const LOCK_FILE_NAME: &str = "instance.lock";
pub const ADDRESS_FILE_NAME: &str = "session.address";
pub const TOKEN_FILE_NAME: &str = "session.token";

/// Takes the exclusive lock of the data folder. It lasts as long as the file
/// returned stays open; the operating system releases it even after a crash.
/// The file itself is empty and never deleted.
pub fn lock_instance(data_dir: &Path) -> Result<File, Cause> {
    let file = owner_only_options()
        .create(true)
        .truncate(false)
        .open(data_dir.join(LOCK_FILE_NAME))
        .map_err(|_| Cause::DataFolderUnavailable)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(Cause::AlreadyRunning),
        Err(TryLockError::Error(_)) => Err(Cause::DataFolderUnavailable),
    }
}

/// Removes what an instance that was killed left behind. Only for the holder
/// of the lock.
pub fn remove_left_behind(data_dir: &Path) -> Result<(), Cause> {
    for name in [ADDRESS_FILE_NAME, TOKEN_FILE_NAME] {
        remove_if_present(&data_dir.join(name)).map_err(|_| Cause::TokenFileUnavailable)?;
    }
    Ok(())
}

/// `http://127.0.0.1:<port>`: the address without the token.
pub fn origin(port: u16) -> String {
    format!("http://{LISTEN_ADDRESS}:{port}")
}

/// The address the person opens; the fragment is never sent to a server.
pub fn address_to_open(origin: &str, token: &str) -> String {
    format!("{origin}/#token={token}")
}

/// The two session files of this process. Dropping the value removes them,
/// so no way out of the process can forget it.
pub struct SessionFiles {
    address_file: PathBuf,
    token_file: PathBuf,
    token: StartupToken,
}

impl SessionFiles {
    /// Writes the address first: whoever finds the token finds the address.
    pub fn write(data_dir: &Path, port: u16, token: StartupToken) -> Result<Self, Cause> {
        let files = SessionFiles {
            address_file: data_dir.join(ADDRESS_FILE_NAME),
            token_file: data_dir.join(TOKEN_FILE_NAME),
            token,
        };
        write_owner_only_file(&files.address_file, &origin(port))
            .and_then(|()| write_owner_only_file(&files.token_file, files.token.expose()))
            .map_err(|_| Cause::TokenFileUnavailable)?;
        Ok(files)
    }

    /// The token file is removed only while it holds this process's token.
    fn remove(&self) -> io::Result<()> {
        let address_removed = remove_if_present(&self.address_file);
        match fs::read_to_string(&self.token_file) {
            Ok(content) if content == self.token.expose() => remove_if_present(&self.token_file)?,
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        address_removed
    }
}

impl Drop for SessionFiles {
    fn drop(&mut self) {
        if self.remove().is_err() {
            logging::log(Event::Warning, &[Field::Cause(Cause::TokenFileUnavailable)]);
        }
    }
}

/// The address of the instance running on this folder, from its two session
/// files. `None` when one is missing or is not what the product writes.
pub fn running_address(data_dir: &Path) -> Option<String> {
    let origin_in_file = fs::read_to_string(data_dir.join(ADDRESS_FILE_NAME)).ok()?;
    let token = fs::read_to_string(data_dir.join(TOKEN_FILE_NAME)).ok()?;
    let port = origin_in_file.rsplit(':').next()?.parse().ok()?;
    (origin_in_file == origin(port) && StartupToken::is_well_formed(&token))
        .then(|| address_to_open(&origin_in_file, &token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_lock_at_a_time_and_the_file_stays() {
        let folder = tempfile::tempdir().unwrap();
        let held = lock_instance(folder.path()).unwrap();
        assert_eq!(
            lock_instance(folder.path()).unwrap_err(),
            Cause::AlreadyRunning
        );
        drop(held);
        assert_eq!(
            fs::read(folder.path().join(LOCK_FILE_NAME)).unwrap(),
            Vec::<u8>::new()
        );
        let missing = folder.path().join("missing");
        assert_eq!(
            lock_instance(&missing).unwrap_err(),
            Cause::DataFolderUnavailable
        );
    }

    #[test]
    fn the_files_hold_the_address_and_the_token_and_go_with_the_value() {
        let folder = tempfile::tempdir().unwrap();
        let read = |name: &str| fs::read_to_string(folder.path().join(name));
        let token = StartupToken::generate();
        let files = SessionFiles::write(folder.path(), 4321, token.clone()).unwrap();
        assert_eq!(read(ADDRESS_FILE_NAME).unwrap(), "http://127.0.0.1:4321");
        assert_eq!(read(TOKEN_FILE_NAME).unwrap(), token.expose());
        drop(files);
        assert!(read(ADDRESS_FILE_NAME).is_err());
        assert!(read(TOKEN_FILE_NAME).is_err());
    }

    #[test]
    fn a_token_file_of_another_process_is_not_removed() {
        let folder = tempfile::tempdir().unwrap();
        let files = SessionFiles::write(folder.path(), 1, StartupToken::generate()).unwrap();
        fs::write(folder.path().join(TOKEN_FILE_NAME), "another").unwrap();
        drop(files);
        assert!(folder.path().join(TOKEN_FILE_NAME).exists());
    }

    #[test]
    fn a_token_file_that_cannot_be_written_leaves_no_address() {
        let folder = tempfile::tempdir().unwrap();
        fs::create_dir(folder.path().join(TOKEN_FILE_NAME)).unwrap();
        let refused = SessionFiles::write(folder.path(), 1, StartupToken::generate());
        assert_eq!(refused.err(), Some(Cause::TokenFileUnavailable));
        assert!(!folder.path().join(ADDRESS_FILE_NAME).exists());
    }

    #[test]
    fn the_running_address_needs_both_files_as_the_product_writes_them() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(running_address(folder.path()), None);
        let token = StartupToken::generate();
        let files = SessionFiles::write(folder.path(), 4321, token.clone()).unwrap();
        assert_eq!(
            running_address(folder.path()),
            Some(format!("http://127.0.0.1:4321/#token={}", token.expose()))
        );
        fs::write(folder.path().join(TOKEN_FILE_NAME), "").unwrap();
        assert_eq!(running_address(folder.path()), None);
        fs::write(folder.path().join(TOKEN_FILE_NAME), token.expose()).unwrap();
        for address in ["http://example.org:4321", "4321", "http://127.0.0.1:x", ""] {
            fs::write(folder.path().join(ADDRESS_FILE_NAME), address).unwrap();
            assert_eq!(running_address(folder.path()), None, "{address:?}");
        }
        drop(files);
    }
}
