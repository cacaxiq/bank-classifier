//! SP-021, Behavior 4 and TC-6, with the real process: a store file that is a
//! link is the file it leads to, whose journal and copy are beside it (C26).
//!
//! Not on Windows: there a link needs a permission that the account of a test
//! does not have. What is particular to its paths has a unit test in `store.rs`.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::io::{Read, Write};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use rusqlite::Connection;
use serde_json::{json, Value};
use tempfile::TempDir;

use crate::process::{data_folder, RunningProcess};
use crate::sp014_contract::{account_address, DELETION};
use crate::sp014_deletion::send_confirmed;
use crate::sp015_store::{COPY, JOURNAL, LIMIT, STORE};
use crate::sp016_private::file;

const REAL: &str = "dados.sqlite";
const REAL_JOURNAL: &str = "dados.sqlite-journal";
const REAL_COPY: &str = "dados.sqlite.before-migration";
const IN_USE: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
const BACKED_UP: usize = 900;

/// A data folder whose store is a link to a file in another folder.
struct Linked {
    folder: TempDir,
    real: TempDir,
}

impl Linked {
    /// To a copy of `store`.
    fn to(store: &Path) -> Self {
        let linked = Linked {
            folder: data_folder(),
            real: data_folder(),
        };
        fs::copy(store, linked.beside(REAL)).unwrap();
        symlink(linked.beside(REAL), linked.folder.path().join(STORE)).unwrap();
        linked
    }

    /// A file in the folder of the real store.
    fn beside(&self, name: &str) -> PathBuf {
        self.real.path().join(name)
    }

    fn start(&self) -> RunningProcess {
        RunningProcess::start(self.folder.path())
    }

    /// Starts and stops; the link is still one, and nothing is left beside it.
    fn open_and_close(&self) {
        let output = self.start().stop("INT");
        assert!(output.status.success());
        let link = fs::symlink_metadata(self.folder.path().join(STORE)).unwrap();
        assert!(link.is_symlink());
        for name in [JOURNAL, COPY] {
            assert!(fs::symlink_metadata(self.folder.path().join(name)).is_err());
        }
    }
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// Every movement, and whether SQLite finds the store whole.
fn content(store: &Path) -> Vec<String> {
    let store = Connection::open(store).unwrap();
    let texts = |sql: &str| -> Vec<String> {
        let mut statement = store.prepare(sql).unwrap();
        let rows = statement.query_map([], |row| row.get(0)).unwrap();
        rows.collect::<Result<_, _>>().unwrap()
    };
    let movements = "SELECT id || movement_date || description || amount_cents
                     FROM transactions ORDER BY id";
    [texts("PRAGMA integrity_check"), texts(movements)].concat()
}

/// Of a store with an account: closed with `BACKED_UP` movements, and later with
/// more.
struct Past {
    folder: TempDir,
    backup: PathBuf,
    now: PathBuf,
    account: String,
}

fn past() -> Past {
    let folder = data_folder();
    let copy = |name: &str| {
        let copy = folder.path().join(name);
        fs::copy(folder.path().join(STORE), &copy).unwrap();
        copy
    };
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    process.import(&account, &file("PRIMEIRO", BACKED_UP));
    process.stop("INT");
    let backup = copy("backup");
    let process = RunningProcess::start(folder.path());
    process.import(&account, &file("SEGUNDO", 1_500));
    process.stop("INT");
    let now = copy("now");
    Past {
        folder,
        backup,
        now,
        account,
    }
}

/// Killed while it deletes the account, with its journal in use beside the real
/// file and the store half written.
fn cut_while_deleting(past: &Past) -> Linked {
    let limit = Instant::now() + LIMIT;
    loop {
        assert!(Instant::now() < limit, "never cut");
        let linked = Linked::to(&past.now);
        let process = linked.start();
        // Waits ready: starting a command takes longer than most commits.
        let mut killer = Command::new("sh")
            .args(["-c", &format!("read now; kill -KILL {}", process.id())])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let journal = linked.beside(REAL_JOURNAL);
        let is_in_use = || {
            let mut start = [0; 8];
            let read = fs::File::open(&journal).and_then(|mut it| it.read_exact(&mut start));
            read.is_ok() && start == IN_USE
        };
        std::thread::scope(|scope| {
            let sent = scope.spawn(|| {
                let address = format!("DELETE {}", account_address(&past.account));
                let answer = send_confirmed(&process, &address);
                answer.map(|mut answer| answer.read_to_string(&mut String::new()))
            });
            while !is_in_use() && !sent.is_finished() {}
            killer.stdin.take().unwrap().write_all(b"now\n").unwrap();
            assert!(killer.wait().unwrap().success());
            let _ = sent.join().unwrap();
        });
        process.output_within(LIMIT);
        for name in ["address", "token", "html", "version"] {
            let _ = fs::remove_file(linked.folder.path().join(format!("session.{name}")));
        }
        if is_in_use() {
            return linked;
        }
    }
}

// SP-021/TC-6: C26, as security wrote it.
#[test]
fn sp021_tc6_a_backup_in_the_place_of_the_real_file_opens_as_it_was() {
    let past = past();
    let expected = content(&past.backup);
    assert_eq!(expected.len(), 1 + BACKED_UP);
    let linked = cut_while_deleting(&past);
    let real = linked.beside(REAL);
    fs::copy(&past.backup, &real).unwrap();
    fs::set_permissions(&real, Permissions::from_mode(0o644)).unwrap();
    linked.open_and_close();
    assert!(!linked.beside(REAL_JOURNAL).exists());
    assert!(content(&real) == expected, "not the content of the backup");
    assert_eq!(mode(&real), 0o644);

    // Without a backup, the journal is undone in the store it is of.
    let linked = cut_while_deleting(&past);
    linked.open_and_close();
    assert!(content(&linked.beside(REAL)) == content(&past.now));
    drop(past.folder);
}

// SP-021/TC-6
#[test]
fn sp021_tc6_deleting_everything_leaves_nothing_beside_the_real_file() {
    let past = past();
    let linked = Linked::to(&past.now);
    fs::copy(&past.now, linked.beside(REAL_COPY)).unwrap();
    let process = linked.start();
    let (status, storage) = process.send_json("GET", "/api/settings/storage", &Value::Null);
    assert_eq!(status, 200);
    let real_folder = linked.real.path().canonicalize().unwrap();
    assert_eq!(storage["location"], json!(real_folder));
    let mut answer = String::new();
    send_confirmed(&process, &format!("POST {DELETION}"))
        .unwrap()
        .read_to_string(&mut answer)
        .unwrap();
    assert!(answer.starts_with("HTTP/1.1 20"));
    process.stop("INT");
    let names: Vec<_> = fs::read_dir(linked.real.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, [REAL], "only the store is left");
    assert_eq!(content(&linked.beside(REAL)).len(), 1);
    let bytes = fs::read(linked.beside(REAL)).unwrap();
    assert!(!bytes.windows(8).any(|part| part == b"PRIMEIRO"));
}

#[test]
fn sp021_the_copy_before_a_migration_is_beside_the_real_file() {
    let old = data_folder();
    let store = old.path().join("old");
    Connection::open(&store)
        .unwrap()
        .execute_batch("CREATE TABLE older (kept TEXT); INSERT INTO older VALUES ('x');")
        .unwrap();
    let linked = Linked::to(&store);
    fs::set_permissions(linked.beside(REAL), Permissions::from_mode(0o644)).unwrap();
    linked.open_and_close();
    let copy = linked.beside(REAL_COPY);
    assert!(fs::read(&copy).unwrap() == fs::read(&store).unwrap());
    assert_eq!(mode(&copy), 0o600);
    assert_eq!(mode(&linked.beside(REAL)), 0o644);
}

#[test]
fn sp021_a_relative_link_and_a_link_to_a_link_are_followed_to_the_end() {
    let past = past();
    let linked = Linked::to(&past.backup);
    let link = linked.folder.path().join(STORE);
    let real_folder = linked.real.path().file_name().unwrap();
    let relative = Path::new("..").join(real_folder).join(REAL);
    let second = linked.folder.path().join("second");
    symlink(&relative, &second).unwrap();
    for target in [relative.as_path(), Path::new("second")] {
        fs::remove_file(&link).unwrap();
        symlink(target, &link).unwrap();
        // A journal that was never used goes, where SQLite would look for it.
        fs::write(linked.beside(REAL_JOURNAL), [0; 512]).unwrap();
        linked.open_and_close();
        assert!(!linked.beside(REAL_JOURNAL).exists());
        assert!(content(&linked.beside(REAL)) == content(&past.backup));
    }
}

// As before: the link is replaced by a new store, and nothing is made where it
// leads.
#[test]
fn sp021_a_link_that_leads_nowhere_is_a_first_start() {
    let (folder, elsewhere) = (data_folder(), data_folder());
    let nowhere = elsewhere.path().join(REAL);
    symlink(&nowhere, folder.path().join(STORE)).unwrap();
    let output = RunningProcess::start(folder.path()).stop("INT");
    assert!(output.status.success());
    let store = fs::symlink_metadata(folder.path().join(STORE)).unwrap();
    assert!(store.is_file());
    assert_eq!(fs::read_dir(elsewhere.path()).unwrap().count(), 0);
}
