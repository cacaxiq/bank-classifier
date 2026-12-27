//! SP-015/TC-7: a refused start is explained in a terminal and nowhere else.
#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use tempfile::TempDir;

use crate::process::{command, command_in_terminal, data_folder, output_within, RunningProcess};
use crate::sp015_store::{update_by_a_newer_program, used_folder, COPY, STORE};

const LIMIT: Duration = Duration::from_secs(20);
const ACCOUNT: &str = "Conta segredo";

/// Everything a start that was refused wrote, with plain line ends.
fn written(mut command: Command) -> String {
    let output = output_within(command.spawn().unwrap(), LIMIT);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout)
        .unwrap()
        .replace("\r\n", "\n")
}

/// Refuses the same start captured and in a terminal. Captured, only the log
/// line is written, and it holds no path; in a terminal, the text and the code
/// (SP-017, Behavior 5). Returns the text.
fn explained(folder: &Path, cause: &str, set: impl Fn(&mut Command)) -> String {
    let [captured, shown] = [command(folder), command_in_terminal(folder)].map(|mut command| {
        set(&mut command);
        written(command)
    });
    assert_eq!(captured.lines().count(), 1, "only the log line: {captured}");
    assert!(
        captured.contains(&format!("\"cause\":\"{cause}\"")),
        "{captured}"
    );
    assert!(!captured.contains(folder.to_str().unwrap()), "{captured}");
    // A second start is no refusal to ask for help with.
    let code = match cause {
        "already_running" => String::new(),
        "migration_failed" => format!("Código: {cause} (migração 1)\n"),
        _ => format!("Código: {cause}\n"),
    };
    let text = shown
        .strip_suffix(&code)
        .unwrap_or_else(|| panic!("the code comes last: {shown}"));
    assert!(!text.contains('{'), "a line of the log: {shown}");
    for secret in [ACCOUNT, "sqlite3", "SQLite", "database", "os error"] {
        assert!(!shown.contains(secret), "{secret:?} was shown: {shown}");
    }
    text.to_string()
}

fn folder_line(folder: &Path) -> String {
    format!("\nPasta de dados: {}\n", folder.display())
}

// SP-015/TC-7
#[test]
fn sp015_tc7_a_damaged_store_is_explained_and_left_as_it_is() {
    let folder = used_folder(ACCOUNT);
    let store = folder.path().join(STORE);
    let mut damaged = fs::read(&store).unwrap();
    damaged[..4096].fill(b'x');
    fs::write(&store, &damaged).unwrap();
    let text = explained(folder.path(), "store_unavailable", |_| {});
    assert!(text.starts_with("O Classificador Bancário não conseguiu abrir os seus dados."));
    assert!(text.ends_with(&folder_line(folder.path())), "{text}");
    assert!(fs::read(&store).unwrap() == damaged);
}

// SP-014/TC-3
#[test]
fn sp014_tc3_a_store_damaged_in_the_middle_is_explained() {
    let folder = used_folder(ACCOUNT);
    let store = folder.path().join(STORE);
    let mut damaged = fs::read(&store).unwrap();
    let length = damaged.len();
    damaged[length * 4 / 10..length * 8 / 10].fill(b'x');
    fs::write(&store, &damaged).unwrap();
    assert_eq!(
        explained(folder.path(), "store_damaged", |_| {}),
        format!(
            "Os seus dados estão danificados e a aplicação não os abriu. Nada foi alterado. \
             Mude o nome da pasta indicada em baixo, para a guardar, e ponha no lugar dela a sua \
             cópia de segurança da pasta, com o nome que ela tinha. Se não tem uma cópia, mude o \
             nome da pasta na mesma: a aplicação volta a abrir, sem dados.{}",
            folder_line(folder.path())
        )
    );
    assert!(fs::read(&store).unwrap() == damaged);
}

// SP-015/TC-7
#[test]
fn sp015_tc7_a_store_that_cannot_be_updated_is_explained() {
    // A table of migration 1 is already there.
    let folder = data_folder();
    rusqlite::Connection::open(folder.path().join(STORE))
        .unwrap()
        .execute_batch("CREATE TABLE rules (mine TEXT);")
        .unwrap();
    let text = explained(folder.path(), "migration_failed", |_| {});
    assert!(text.starts_with("Não foi possível atualizar os seus dados para esta versão."));
    assert!(text.ends_with("com o código abaixo.\n"), "{text}");
    assert!(!text.contains("Pasta de dados"));

    fs::remove_file(folder.path().join(COPY)).unwrap();
    fs::create_dir(folder.path().join(COPY)).unwrap();
    let text = explained(folder.path(), "migration_copy_failed", |_| {});
    assert!(text.starts_with("Antes de atualizar os seus dados, a aplicação faz uma cópia"));
    assert!(text.ends_with(&folder_line(folder.path())), "{text}");
}

// SP-015/TC-7
#[test]
fn sp015_tc7_a_store_of_a_newer_program_is_explained() {
    let folder = used_folder(ACCOUNT);
    update_by_a_newer_program(folder.path());
    let text = explained(folder.path(), "store_newer_than_program", |_| {});
    assert_eq!(
        text,
        "Os seus dados foram gravados por uma versão mais recente da aplicação. Nada foi \
         alterado. Use essa versão ou uma posterior.\n"
    );
}

/// A data folder that cannot be made: its parent is a file. Permissions would
/// not stop a test that runs as the administrator.
fn unusable_folder() -> (TempDir, PathBuf) {
    let parent = data_folder();
    let file = parent.path().join("file");
    fs::write(&file, "").unwrap();
    let folder = file.join("data");
    (parent, folder)
}

// SP-015/TC-7
#[test]
fn sp015_tc7_a_folder_that_cannot_be_used_is_explained() {
    let (_parent, folder) = unusable_folder();
    let text = explained(&folder, "data_folder_unavailable", |_| {});
    assert!(text.starts_with("Não foi possível usar a pasta de dados."));
    assert!(text.ends_with(&folder_line(&folder)), "{text}");
}

// SP-015/TC-7
#[test]
fn sp015_tc7_a_taken_port_and_wrong_settings_are_explained() {
    let folder = data_folder();
    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = taken.local_addr().unwrap().port().to_string();
    for (cause, name, value, start) in [
        (
            "port_unavailable",
            "BANK_CLASSIFIER_PORT",
            port.as_str(),
            "A porta definida em BANK_CLASSIFIER_PORT está a ser usada por outro programa.",
        ),
        (
            "setting_invalid",
            "BANK_CLASSIFIER_PORT",
            "http",
            "Uma definição não é válida.",
        ),
        (
            "listen_address_not_loopback",
            "BANK_CLASSIFIER_ADDRESS",
            "0.0.0.0",
            "A definição BANK_CLASSIFIER_ADDRESS só aceita 127.0.0.1",
        ),
    ] {
        let text = explained(folder.path(), cause, |command| {
            command.env(name, value);
        });
        assert!(text.starts_with(start), "{text}");
        assert!(!text.contains("Pasta de dados"), "{text}");
    }
}

// SP-015/TC-7; SP-002/TC-7
#[test]
fn sp015_tc7_a_second_start_shows_the_address_in_the_terminal_only() {
    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    let (port, token) = (running.port, running.token());
    assert!(!written(command(folder.path())).contains(&token));
    let text = explained(folder.path(), "already_running", |_| {});
    assert_eq!(
        text,
        format!(
            "O Classificador Bancário já está a correr. Abra este endereço no navegador:\n\
             http://127.0.0.1:{port}/#token={token}\n"
        )
    );
}
