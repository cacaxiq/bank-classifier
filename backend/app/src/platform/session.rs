//! What a running instance keeps in the data folder: the lock that allows one
//! instance per folder and the session files that tell the owner how to reach
//! it (ADR 0010, ADR 0015, SP-017).

use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::files::{owner_only_options, remove_if_present, write_owner_only_file};
use super::logging::{self, Cause, Event, Field};
use super::settings::LISTEN_ADDRESS;
use super::token::StartupToken;
use super::window::VERSION;

pub const LOCK_FILE_NAME: &str = "instance.lock";
pub const ADDRESS_FILE_NAME: &str = "session.address";
pub const TOKEN_FILE_NAME: &str = "session.token";
/// The page that leads the browser to the address with the token.
pub const PAGE_FILE_NAME: &str = "session.html";
pub const VERSION_FILE_NAME: &str = "session.version";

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

/// The lock, also when the instance that has it is about to leave it. One that
/// is stopping has no address any more, and one that is starting has none yet;
/// both are waited for until `limit`. `on_wait` is called once, when the wait
/// begins. An instance with an address is running, and has the folder.
pub fn lock_when_free(
    data_dir: &Path,
    limit: Duration,
    on_wait: impl FnOnce(),
) -> Result<File, Cause> {
    let until = Instant::now() + limit;
    let mut on_wait = Some(on_wait);
    loop {
        let lock = lock_instance(data_dir);
        let is_busy = matches!(lock, Err(Cause::AlreadyRunning));
        if !is_busy || running_address(data_dir).is_some() || Instant::now() > until {
            return lock;
        }
        if let Some(on_wait) = on_wait.take() {
            on_wait();
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Removes what an instance that was killed left behind. Only for the holder
/// of the lock.
pub fn remove_left_behind(data_dir: &Path) -> Result<(), Cause> {
    for name in [
        ADDRESS_FILE_NAME,
        VERSION_FILE_NAME,
        PAGE_FILE_NAME,
        TOKEN_FILE_NAME,
    ] {
        remove_if_present(&data_dir.join(name)).map_err(|_| Cause::TokenFileUnavailable)?;
    }
    Ok(())
}

/// `http://127.0.0.1:<port>`: the address without the token.
pub fn origin(port: u16) -> String {
    format!("http://{LISTEN_ADDRESS}:{port}")
}

/// The address the person opens. The fragment is never sent to a server, but
/// the browser keeps it: the interface takes the token out of the address bar,
/// and the whole address, with the token, stays in the history of the browser,
/// which may synchronise it with other computers (C17). Once this program has
/// stopped that is harmless: the token is accepted by no other start, each of
/// which makes its own. Until then the address answers on this computer only.
pub fn address_to_open(origin: &str, token: &str) -> String {
    format!("{origin}/#token={token}")
}

/// The page a browser opens as a file. No script: `refresh` leads on at once,
/// and the link is for a browser that does not follow it.
fn page(address: &str) -> String {
    let address = escaped(address);
    format!(
        "<!DOCTYPE html>\n\
         <html lang=\"pt-PT\">\n\
         <head>\n\
         <meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width\">\n\
         <meta name=\"referrer\" content=\"no-referrer\">\n\
         <meta http-equiv=\"refresh\" content=\"0; url={address}\">\n\
         <title>Classificador Bancário</title>\n\
         </head>\n\
         <body>\n\
         <main>\n\
         <h1>Classificador Bancário</h1>\n\
         <p><a href=\"{address}\">Abrir o Classificador Bancário</a></p>\n\
         </main>\n\
         </body>\n\
         </html>\n"
    )
}

/// As text of HTML, also between quotes.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// The session files of this process. Dropping the value removes them,
/// so no way out of the process can forget it.
pub struct SessionFiles {
    address_file: PathBuf,
    version_file: PathBuf,
    page_file: PathBuf,
    token_file: PathBuf,
    token: StartupToken,
}

impl SessionFiles {
    /// Writes the token last: whoever finds it finds the others.
    pub fn write(data_dir: &Path, port: u16, token: StartupToken) -> Result<Self, Cause> {
        let files = SessionFiles {
            address_file: data_dir.join(ADDRESS_FILE_NAME),
            version_file: data_dir.join(VERSION_FILE_NAME),
            page_file: data_dir.join(PAGE_FILE_NAME),
            token_file: data_dir.join(TOKEN_FILE_NAME),
            token,
        };
        let origin = origin(port);
        let page = page(&address_to_open(&origin, files.token.expose()));
        write_owner_only_file(&files.address_file, &origin)
            .and_then(|()| write_owner_only_file(&files.version_file, VERSION))
            .and_then(|()| write_owner_only_file(&files.page_file, &page))
            .and_then(|()| write_owner_only_file(&files.token_file, files.token.expose()))
            .map_err(|_| Cause::TokenFileUnavailable)?;
        Ok(files)
    }

    /// The token file is removed only while it holds this process's token. One
    /// that cannot be removed does not keep the others.
    fn remove(&self) -> io::Result<()> {
        let removed = [&self.address_file, &self.version_file, &self.page_file]
            .map(|file| remove_if_present(file));
        match fs::read_to_string(&self.token_file) {
            Ok(content) if content == self.token.expose() => remove_if_present(&self.token_file)?,
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        removed.into_iter().collect()
    }
}

impl Drop for SessionFiles {
    fn drop(&mut self) {
        if self.remove().is_err() {
            logging::log(Event::Warning, &[Field::Cause(Cause::TokenFileUnavailable)]);
        }
    }
}

/// The version of the instance running on this folder. `None` also for one of
/// before there was a version.
pub fn running_version(data_dir: &Path) -> Option<String> {
    fs::read_to_string(data_dir.join(VERSION_FILE_NAME)).ok()
}

/// The address of the instance running on this folder, from its session files.
/// `None` when one is missing or is not what the product writes.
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
    use std::cell::Cell;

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

    // Review of cycle 07, 4: another instance holds the folder and has no
    // address, because it is stopping or starting.
    #[test]
    fn a_folder_that_is_being_left_is_waited_for() {
        const LONG: Duration = Duration::from_secs(600);
        let folder = tempfile::tempdir().unwrap();
        let taken = Cell::new(Some(lock_instance(folder.path()).unwrap()));
        let waited = Cell::new(0);
        let lock = lock_when_free(folder.path(), LONG, || {
            waited.set(waited.get() + 1);
            drop(taken.take());
        });
        assert!(lock.is_ok());
        assert_eq!(waited.get(), 1, "said once");
        drop(lock);
        let free = lock_when_free(folder.path(), LONG, || panic!("nobody has it"));
        assert!(free.is_ok());
    }

    #[test]
    fn a_folder_whose_instance_has_an_address_is_not_waited_for() {
        const LONG: Duration = Duration::from_secs(600);
        let folder = tempfile::tempdir().unwrap();
        let _held = lock_instance(folder.path()).unwrap();
        // The other one was starting, and has started meanwhile.
        let files = Cell::new(None);
        let start = || {
            let token = StartupToken::generate();
            files.set(Some(SessionFiles::write(folder.path(), 1, token).unwrap()));
        };
        let refused = lock_when_free(folder.path(), LONG, start);
        assert_eq!(refused.unwrap_err(), Cause::AlreadyRunning);
        let refused = lock_when_free(folder.path(), LONG, || panic!("it has an address"));
        assert_eq!(refused.unwrap_err(), Cause::AlreadyRunning);
        drop(files.take());

        let refused = lock_when_free(folder.path(), Duration::from_millis(1), || {});
        assert_eq!(refused.unwrap_err(), Cause::AlreadyRunning);
    }

    #[test]
    fn the_files_hold_the_address_and_the_token_and_go_with_the_value() {
        let folder = tempfile::tempdir().unwrap();
        let read = |name: &str| fs::read_to_string(folder.path().join(name));
        let token = StartupToken::generate();
        let files = SessionFiles::write(folder.path(), 4321, token.clone()).unwrap();
        assert_eq!(read(ADDRESS_FILE_NAME).unwrap(), "http://127.0.0.1:4321");
        assert_eq!(read(TOKEN_FILE_NAME).unwrap(), token.expose());
        assert_eq!(read(VERSION_FILE_NAME).unwrap(), VERSION);
        let page = read(PAGE_FILE_NAME).unwrap();
        let address = address_to_open(&origin(4321), token.expose());
        assert!(page.contains(&format!("content=\"0; url={address}\"")));
        assert!(page.contains(&format!(
            "<a href=\"{address}\">Abrir o Classificador Bancário</a>"
        )));
        drop(files);
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn the_page_has_no_script_and_nothing_ends_its_quotes() {
        let page = page("a\"b'c<script>&");
        assert!(page.contains("href=\"a&quot;b&#39;c&lt;script&gt;&amp;\""));
        assert!(!page.contains("<script"));
    }

    #[test]
    fn what_a_killed_instance_left_is_removed() {
        let folder = tempfile::tempdir().unwrap();
        std::mem::forget(SessionFiles::write(folder.path(), 1, StartupToken::generate()).unwrap());
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 4);
        remove_left_behind(folder.path()).unwrap();
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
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
        // Only what was in the way: the page holds the token too.
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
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
