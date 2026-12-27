//! SP-014, Behavior 6 with the real process: a journal left by a process that
//! was killed is undone in the store it is of, and in no other (C23, C24).
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::io::{Read, Write};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use bank_classifier::testing::statements::Pseudorandom;
use rusqlite::types::Value as Stored;
use rusqlite::Connection;
use serde_json::{json, Value};
use tempfile::TempDir;

use crate::process::{command, data_folder, logged, output_within, RunningProcess};
use crate::sp003_import::{mapping_shown, IMPORT, PREVIEW};
use crate::sp006_contract::RULES;
use crate::sp010_contract::import_address;
use crate::sp014_contract::{account_address, DELETION};
use crate::sp015_store::{COPY, JOURNAL, LIMIT, STORE};
use crate::sp016_private::{file, found};

const IN_USE: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];

/// Every row of every table, and whether SQLite finds the store whole.
fn dump(folder: &Path) -> Vec<String> {
    dump_without(folder, &[])
}

/// The same without the columns that are drawn at each start.
fn dump_without(folder: &Path, drawn: &[&str]) -> Vec<String> {
    let connection = Connection::open(folder.join(STORE)).unwrap();
    let texts = |sql: &str| -> Vec<String> {
        let mut statement = connection.prepare(sql).unwrap();
        let rows = statement.query_map([], |row| row.get(0)).unwrap();
        rows.collect::<Result<_, _>>().unwrap()
    };
    let mut all = texts("PRAGMA integrity_check");
    let broken: u32 = connection
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .unwrap();
    all.push(format!("{broken} broken references"));
    for table in texts("SELECT name FROM sqlite_schema WHERE type = 'table'") {
        let columns = texts(&format!("SELECT name FROM pragma_table_info('{table}')"));
        let kept: Vec<_> = columns
            .into_iter()
            .filter(|name| !drawn.contains(&name.as_str()))
            .collect();
        let mut statement = connection
            .prepare(&format!("SELECT {} FROM {table}", kept.join(", ")))
            .unwrap();
        let mut rows: Vec<String> = statement
            .query_map([], |row| {
                let values: Vec<Stored> = (0..kept.len())
                    .map(|index| row.get(index))
                    .collect::<Result<_, _>>()?;
                Ok(format!("{table} {values:?}"))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        rows.sort();
        all.extend(rows);
    }
    all
}

/// What a first start leaves, told without identifiers and instants.
const DRAWN: [&str; 5] = [
    "id",
    "category_id",
    "created_at",
    "applied_at",
    "updated_at",
];

fn copy_folder(from: &Path) -> TempDir {
    let to = data_folder();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), to.path().join(entry.file_name())).unwrap();
    }
    to
}

fn replace_folder(folder: &Path, by: &Path) {
    for entry in fs::read_dir(folder).unwrap() {
        fs::remove_file(entry.unwrap().path()).unwrap();
    }
    for entry in fs::read_dir(by).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), folder.join(entry.file_name())).unwrap();
    }
}

/// A store with a past, and the backups that were made of it.
struct Past {
    /// As it is now, closed.
    now: TempDir,
    /// Earlier, closed, the oldest first; and the oldest one, used elsewhere
    /// for as many changes as this one.
    backups: Vec<TempDir>,
    /// To delete.
    account: String,
    import: String,
    /// To import, and with what.
    new_file: Vec<u8>,
    mapping: String,
}

const KEPT: usize = 700;
const NEW: usize = 1_500;

fn past() -> Past {
    let now = data_folder();
    let mut backups = Vec::new();
    let process = RunningProcess::start(now.path());
    let account = process.new_account("Conta");
    let first = process.import(&account, &file("PRIMEIRO", 1_500));
    process.stop("INT");
    backups.push(copy_folder(now.path()));

    // The same steps in both, with other movements: the change counters are
    // the same, and nothing else tells them apart.
    let elsewhere = copy_folder(now.path());
    for (folder, marker) in [(now.path(), "SEGUNDO"), (elsewhere.path(), "ALHURES")] {
        for step in 0..3 {
            let process = RunningProcess::start(folder);
            process.import(&account, &file(marker, 300));
            let (_, categories) = process.send_json("GET", "/api/categories", &Value::Null);
            let rule = json!({
                "text": format!("COMPRA {step:02}"), "direction": "both",
                "category_id": categories[step + 2]["id"]
            });
            assert_eq!(process.send_json("POST", RULES, &rule).0, 201);
            if step == 1 {
                let other = process.new_account("Outra");
                process.import(&other, &file("OUTRAFICA", KEPT));
            }
            process.stop("INT");
            if step < 2 && folder == now.path() {
                backups.push(copy_folder(folder));
            }
        }
    }
    let counter = |folder: &Path| fs::read(folder.join(STORE)).unwrap()[24..28].to_vec();
    assert_eq!(counter(now.path()), counter(elsewhere.path()));
    backups.push(elsewhere);

    let scratch = copy_folder(now.path());
    let process = RunningProcess::start(scratch.path());
    let new_file = file("CORTADO", NEW);
    let parts = [("account_id", account.as_bytes()), ("file", &new_file[..])];
    let (_, preview) = process.post_statement(PREVIEW, &parts);
    let mapping = mapping_shown(&serde_json::from_str(&preview).unwrap()).to_string();
    Past {
        now,
        backups,
        account,
        import: first["import"]["id"].as_str().unwrap().to_string(),
        new_file,
        mapping,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    Import,
    DeleteImport,
    DeleteAccount,
    DeleteEverything,
}

const CHANGES: [Change; 4] = [
    Change::Import,
    Change::DeleteImport,
    Change::DeleteAccount,
    Change::DeleteEverything,
];

impl Past {
    /// Nothing when the process ended before it answered.
    fn send(&self, process: &RunningProcess, change: Change) -> Option<()> {
        let address = match change {
            Change::Import => {
                let parts = [
                    ("account_id", self.account.as_bytes()),
                    ("file", &self.new_file[..]),
                    ("mapping", self.mapping.as_bytes()),
                ];
                return process
                    .try_post_statement(IMPORT, &parts)
                    .map(|(status, _)| assert_eq!(status, 201));
            }
            Change::DeleteImport => format!("DELETE {}", import_address(&self.import)),
            Change::DeleteAccount => format!("DELETE {}", account_address(&self.account)),
            Change::DeleteEverything => format!("POST {DELETION}"),
        };
        let mut answer = String::new();
        crate::sp014_deletion::send_confirmed(process, &address)?
            .read_to_string(&mut answer)
            .ok()?;
        (!answer.is_empty()).then(|| assert!(answer.starts_with("HTTP/1.1 20"), "{answer}"))
    }

    /// The store after a change that was not cut, as `known` tells it.
    fn after(&self, change: Change) -> Vec<String> {
        let folder = copy_folder(self.now.path());
        let process = RunningProcess::start(folder.path());
        self.send(&process, change).unwrap();
        process.stop("INT");
        self.known(folder.path(), change)
    }

    /// What does not depend on what a change draws.
    fn known(&self, folder: &Path, change: Change) -> Vec<String> {
        match change {
            Change::DeleteImport | Change::DeleteAccount => dump(folder),
            Change::DeleteEverything => dump_without(folder, &DRAWN),
            Change::Import => dump_without(
                folder,
                &["id", "import_id", "imported_at", "transaction_id"],
            ),
        }
    }
}

/// When the process is killed.
#[derive(Debug, Clone, Copy)]
enum Moment {
    After(Duration),
    /// This long after the journal is in use for the first or second time: the
    /// commit, and the rewriting of "delete everything".
    InCommit(usize, Duration),
}

fn kill_at(past: &Past, folder: &Path, change: Change, moment: Moment) {
    let process = RunningProcess::start(folder);
    let journal = folder.join(JOURNAL);
    // Waits ready: starting a command takes longer than most commits.
    let mut killer = Command::new("sh")
        .args(["-c", &format!("read now; kill -KILL {}", process.id())])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::scope(|scope| {
        let sent = scope.spawn(|| past.send(&process, change));
        match moment {
            Moment::After(delay) => std::thread::sleep(delay),
            Moment::InCommit(time, delay) => {
                let is_in_use = || {
                    let mut start = [0; 8];
                    let read =
                        fs::File::open(&journal).and_then(|mut it| it.read_exact(&mut start));
                    read.is_ok() && start == IN_USE
                };
                for part in 0..time {
                    while part > 0 && is_in_use() && !sent.is_finished() {}
                    while !is_in_use() && !sent.is_finished() {}
                }
                std::thread::sleep(delay);
            }
        }
        killer.stdin.take().unwrap().write_all(b"now\n").unwrap();
        assert!(killer.wait().unwrap().success());
        let _ = sent.join().unwrap();
    });
    process.output_within(LIMIT);
    clear_session(folder);
}

fn clear_session(folder: &Path) {
    for name in ["address", "token", "html", "version"] {
        let _ = fs::remove_file(folder.join(format!("session.{name}")));
    }
}

/// Whether there is a journal in use and the store is not as it was. The first
/// page is the first one written.
fn is_half_written(folder: &Path) -> bool {
    let Ok(journal) = fs::read(folder.join(JOURNAL)) else {
        return false;
    };
    let store = fs::read(folder.join(STORE)).unwrap();
    let (records, _) = journal[journal.len().min(512)..].as_chunks::<4_104>();
    let first = records.iter().find(|record| record[..4] == [0, 0, 0, 1]);
    journal.starts_with(&IN_USE) && first.is_some_and(|kept| store[..100] != kept[4..104])
}

/// Kills until the store is half written.
fn cut_in(past: &Past, change: Change, time: usize) -> TempDir {
    let limit = Instant::now() + LIMIT;
    for step in 0.. {
        assert!(Instant::now() < limit, "never cut");
        let folder = copy_folder(past.now.path());
        let delay = Duration::from_micros(step % 20 * 100);
        kill_at(past, folder.path(), change, Moment::InCommit(time, delay));
        if is_half_written(folder.path()) {
            return folder;
        }
    }
    unreachable!()
}

fn start_and_stop(folder: &Path) {
    let output = RunningProcess::start(folder).stop("INT");
    assert!(output.status.success());
    let journal = folder.join(JOURNAL);
    assert!(fs::symlink_metadata(journal).is_err(), "a journal stays");
}

/// Whether the product does not start. One that does is stopped.
fn is_refused(folder: &Path) -> bool {
    let mut child = command(folder).spawn().unwrap();
    let limit = Instant::now() + LIMIT;
    loop {
        assert!(Instant::now() < limit, "neither started nor refused");
        if let Some(status) = child.try_wait().unwrap() {
            assert_eq!(status.code(), Some(2));
            return true;
        }
        if folder.join("session.token").exists() {
            child.kill().unwrap();
            child.wait().unwrap();
            clear_session(folder);
            start_and_stop(folder);
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Refused with this cause, twice, with the store, the copy and the journal as
/// they were.
fn assert_refused(folder: &Path, cause: &str, case: &str) {
    let files = || [STORE, COPY, JOURNAL].map(|name| fs::read(folder.join(name)).ok());
    let before = files();
    for _ in 0..2 {
        let output = output_within(command(folder).spawn().unwrap(), LIMIT);
        assert_eq!(output.status.code(), Some(2), "{case}");
        assert_eq!(
            logged(&output.stdout),
            [json!({ "event": "start_refused", "cause": cause })],
            "{case}"
        );
        assert!(files() == before, "a file changed: {case}");
    }
}

/// Every commit there is to cut: "delete everything" has two.
const COMMITS: [(Change, usize); 5] = [
    (Change::Import, 1),
    (Change::DeleteImport, 1),
    (Change::DeleteAccount, 1),
    (Change::DeleteEverything, 1),
    (Change::DeleteEverything, 2),
];

// C23: without any damage, with every backup of the same store.
#[test]
fn sp014_c23_a_backup_put_in_the_place_of_a_cut_store_opens_as_it_was() {
    let past = past();
    for (change, time) in COMMITS {
        let cut = cut_in(&past, change, time);
        for (position, backup) in past.backups.iter().chain([&past.now]).enumerate() {
            let folder = copy_folder(cut.path());
            fs::copy(backup.path().join(STORE), folder.path().join(STORE)).unwrap();
            start_and_stop(folder.path());
            assert!(
                dump(folder.path()) == dump(backup.path()),
                "{change:?} {time}, backup {position}"
            );
        }
    }
}

// Finding 1 of the review: the whole story, with a damaged store.
#[test]
fn sp014_c23_the_store_is_damaged_refused_and_replaced() {
    let past = past();
    let folder = cut_in(&past, Change::DeleteAccount, 1);
    let store = folder.path().join(STORE);
    // The journal does not have the pages that the change did not touch.
    let mut content = fs::read(&store).unwrap();
    let root: usize = Connection::open(past.now.path().join(STORE))
        .unwrap()
        .query_row(
            "SELECT rootpage FROM sqlite_schema WHERE name = 'categories'",
            [],
            |row| row.get::<_, u32>(0),
        )
        .unwrap() as usize;
    content[(root - 1) * 4_096..root * 4_096].fill(b'x');
    fs::write(&store, content).unwrap();
    assert_refused(folder.path(), "store_damaged", "damaged");

    for backup in &past.backups {
        let folder = copy_folder(folder.path());
        fs::copy(backup.path().join(STORE), folder.path().join(STORE)).unwrap();
        start_and_stop(folder.path());
        assert!(dump(folder.path()) == dump(backup.path()));
    }
}

// C24 and finding 2: the store is taken away and nothing is put back.
#[test]
fn sp014_c24_without_a_store_it_is_a_first_start_without_the_old_journal() {
    let past = past();
    let new = data_folder();
    start_and_stop(new.path());
    for (change, time) in COMMITS {
        let folder = cut_in(&past, change, time);
        fs::remove_file(folder.path().join(STORE)).unwrap();
        if change == Change::DeleteAccount {
            assert!(found(folder.path(), "COMPRA 0") > 0, "of the old journal");
        }
        start_and_stop(folder.path());
        assert!(dump_without(folder.path(), &DRAWN) == dump_without(new.path(), &DRAWN));
        for marker in ["COMPRA 0", "PRIMEIRO", "OUTRAFICA", "CORTADO"] {
            assert_eq!(found(folder.path(), marker), 0, "{change:?} {marker}");
        }
        start_and_stop(folder.path());
    }
}

// In doubt nothing is opened: a journal that SQLite would undo in part, or
// that is not the one it wrote.
#[test]
fn sp014_a_journal_that_cannot_be_judged_refuses_the_start() {
    let past = past();
    let cut = cut_in(&past, Change::DeleteAccount, 1);
    let whole = fs::read(cut.path().join(JOURNAL)).unwrap();
    let records = (whole.len() - 512) / 4_104;
    assert!(records > 10);
    let with = |change: &dyn Fn(&mut Vec<u8>)| {
        let mut journal = whole.clone();
        change(&mut journal);
        journal
    };
    let record = |index: usize| 512 + index * 4_104;
    let first = (0..records)
        .find(|index| whole[record(*index)..][..4] == [0, 0, 0, 1])
        .unwrap();
    let cases = [
        ("cut", with(&|it| it.truncate(record(records / 2) + 9))),
        ("cut header", with(&|it| it.truncate(20))),
        ("magic zeroed", with(&|it| it[..12].fill(0))),
        ("magic damaged", with(&|it| it[3] ^= 1)),
        ("no records", with(&|it| it[8..12].fill(0))),
        ("a record damaged", with(&|it| it[record(3) + 4 + 96] ^= 1)),
        ("no first page", with(&|it| it[record(first) + 3] = 2)),
        ("of several stores", with(&|it| it.extend(IN_USE))),
    ];
    for (name, journal) in cases {
        let folder = copy_folder(cut.path());
        fs::write(folder.path().join(JOURNAL), &journal).unwrap();
        assert_refused(folder.path(), "journal_uncertain", name);
        // The way out of the text: another folder in its place.
        replace_folder(folder.path(), past.backups[1].path());
        start_and_stop(folder.path());
        assert!(dump(folder.path()) == dump(past.backups[1].path()));
    }
    // The one that was not touched is undone.
    start_and_stop(cut.path());
    assert!(dump(cut.path()) == dump(past.now.path()));
}

// SQLite writes the first bytes of a journal when all of it is on the disk, and
// only then the store. Killed before that there is nothing to undo.
#[test]
fn sp014_a_journal_that_was_never_used_goes() {
    let past = past();
    let cut = cut_in(&past, Change::DeleteAccount, 1);
    let mut journal = fs::read(cut.path().join(JOURNAL)).unwrap();
    journal[..12].fill(0);
    let whole = journal.len();
    for length in [0, 100, 512, 9_000, whole] {
        for backup in [&past.now, &past.backups[0]] {
            let folder = copy_folder(backup.path());
            fs::write(folder.path().join(JOURNAL), &journal[..length]).unwrap();
            start_and_stop(folder.path());
            assert!(dump(folder.path()) == dump(backup.path()), "{length}");
        }
    }
}

// C25: what a link leads to is not a file of the product.
#[test]
fn sp014_c25_a_link_in_the_folder_changes_nothing_outside() {
    let outside = data_folder();
    let hers = outside.path().join("hers");
    fs::write(&hers, "of somebody").unwrap();
    fs::set_permissions(&hers, Permissions::from_mode(0o755)).unwrap();
    for name in [
        COPY,
        JOURNAL,
        "bank-classifier.log",
        "bank-classifier.earlier.log",
    ] {
        for with_a_store in [false, true] {
            let folder = data_folder();
            if with_a_store {
                start_and_stop(folder.path());
            }
            symlink(&hers, folder.path().join(name)).unwrap();
            start_and_stop(folder.path());
            assert_eq!(fs::read(&hers).unwrap(), b"of somebody", "{name}");
            let mode = fs::metadata(&hers).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o755, "{name}");
        }
    }
}

/// What she does after the program was killed.
#[derive(Debug, Clone, Copy)]
enum Then {
    Nothing,
    /// Of a backup, as in the folder.
    RestoresTheFile,
    RestoresTheFolder,
    /// Keeps the folder of the cut, starts with a backup, and puts it back.
    PutsTheCutFolderBack,
    /// Damaged, refused, and then the file.
    IsRefusedAndRestores,
    TakesTheStoreAway,
}

/// One trial. What was cut, to be counted.
fn trial(past: &Past, after: &[Vec<String>], random: &mut Pseudorandom) -> String {
    let change = random.below(CHANGES.len());
    let micros = |random: &mut Pseudorandom, most| Duration::from_micros(random.below(most) as u64);
    let moment = match random.below(5) {
        0 => Moment::After(micros(random, 60_000)),
        1 | 2 if CHANGES[change] == Change::DeleteEverything => {
            Moment::InCommit(2, micros(random, 2_000))
        }
        _ => Moment::InCommit(1, micros(random, 3_000)),
    };
    let backup = random.below(past.backups.len() + 1);
    let then = match random.below(8) {
        0 | 1 => Then::Nothing,
        2 | 3 => Then::RestoresTheFile,
        4 => Then::RestoresTheFolder,
        5 => Then::PutsTheCutFolderBack,
        6 => Then::IsRefusedAndRestores,
        _ => Then::TakesTheStoreAway,
    };
    let told = format!("{:?}, {moment:?}, {then:?} {backup}", CHANGES[change]);
    let backup = past.backups.get(backup).unwrap_or(&past.now).path();
    let folder = copy_folder(past.now.path());
    let store = folder.path().join(STORE);
    kill_at(past, folder.path(), CHANGES[change], moment);
    let was_cut = is_half_written(folder.path());

    let assert_whole = |folder: &Path| {
        let is_known = dump(folder) == after[CHANGES.len()]
            || past.known(folder, CHANGES[change]) == after[change];
        assert!(is_known, "neither before nor after: {told}");
    };
    let is_the_backup = || assert!(dump(folder.path()) == dump(backup), "a mixture: {told}");
    match then {
        Then::Nothing => {
            start_and_stop(folder.path());
            assert_whole(folder.path());
        }
        Then::RestoresTheFile => {
            fs::copy(backup.join(STORE), &store).unwrap();
            start_and_stop(folder.path());
            is_the_backup();
        }
        Then::RestoresTheFolder => {
            replace_folder(folder.path(), backup);
            start_and_stop(folder.path());
            is_the_backup();
        }
        Then::PutsTheCutFolderBack => {
            let kept = copy_folder(folder.path());
            replace_folder(folder.path(), backup);
            start_and_stop(folder.path());
            is_the_backup();
            replace_folder(folder.path(), kept.path());
            start_and_stop(folder.path());
            assert_whole(folder.path());
        }
        Then::IsRefusedAndRestores => {
            let mut content = fs::read(&store).unwrap();
            let length = content.len();
            content[length * 4 / 10..length * 8 / 10].fill(b'x');
            fs::write(&store, content).unwrap();
            if is_refused(folder.path()) {
                fs::copy(backup.join(STORE), &store).unwrap();
                start_and_stop(folder.path());
                is_the_backup();
            } else {
                // The journal had every page that was damaged.
                assert_whole(folder.path());
            }
        }
        Then::TakesTheStoreAway => {
            fs::remove_file(&store).unwrap();
            start_and_stop(folder.path());
            let everything = CHANGES
                .iter()
                .position(|one| *one == Change::DeleteEverything);
            let is_new =
                past.known(folder.path(), Change::DeleteEverything) == after[everything.unwrap()];
            assert!(is_new && found(folder.path(), "COMPRA 0") == 0, "{told}");
        }
    }
    let cut = match moment {
        _ if !was_cut => "not half written",
        Moment::InCommit(2, _) => "half rewritten",
        _ => "half written",
    };
    format!("{then:?}, {cut}")
}

/// Kills at any moment of every change, and everything she can do afterwards.
/// Many more: `TRIALS=2000 cargo test --release --test business sp014_trial -- --nocapture`
#[test]
fn sp014_trial_what_opens_after_a_kill_is_always_a_whole_state_that_existed() {
    let number = |name: &str, usual: usize| {
        let value = std::env::var(name).ok();
        value.map_or(usual, |value| value.parse().unwrap())
    };
    let trials = number("TRIALS", 60);
    let seed = number("SEED", 1);
    let past = past();
    // After each change, and before all of them.
    let mut after: Vec<_> = CHANGES.iter().map(|one| past.after(*one)).collect();
    after.push(dump(past.now.path()));
    let next = AtomicUsize::new(0);
    let mut seen: Vec<String> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    let mut seen = Vec::new();
                    loop {
                        let trial_number = next.fetch_add(1, Ordering::Relaxed);
                        if trial_number >= trials {
                            return seen;
                        }
                        let seed = seed * 1_000_003 + trial_number;
                        let mut random = Pseudorandom::new(seed as u64);
                        seen.push(trial(&past, &after, &mut random));
                    }
                })
            })
            .collect();
        let seen = workers.into_iter().map(|worker| worker.join().unwrap());
        seen.flatten().collect()
    });
    seen.sort();
    for group in seen.chunk_by(|one, other| one == other) {
        println!("{:5} {}", group.len(), group[0]);
    }
    assert_eq!(seen.len(), trials);
}
