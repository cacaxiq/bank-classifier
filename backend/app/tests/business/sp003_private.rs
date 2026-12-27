//! S-001/AC-11, AC-14 and SP-003/TC-2: what is never kept, shown or logged.
//! The real process runs with a temporary folder of its own, so that what it
//! leaves there and what it writes can be inspected.
#![cfg(unix)]

use std::path::Path;
use std::process::Output;

use bank_classifier::testing::statements::{
    amount_text, Statement, TextEncoding, BALANCES_ABOVE, FOOTER,
};
use serde_json::{json, Value};
use tempfile::TempDir;

use crate::process::{command, data_folder, logged, RunningProcess};
use crate::sp003_upload::ROUTES;

const PREVIEW: &str = ROUTES[0];
const IMPORT: &str = ROUTES[1];
const ACCOUNT_NAME: &str = "Conta segredo";
const ACCOUNT_NUMBER: &str = "0000MARCA0000";

struct Private {
    process: RunningProcess,
    folder: TempDir,
    temporary: TempDir,
    account: String,
}

impl Private {
    fn start() -> Self {
        let (folder, temporary) = (data_folder(), data_folder());
        let mut command = command(folder.path());
        command.env("TMPDIR", temporary.path());
        let process = RunningProcess::spawn(command, folder.path());
        let (port, token) = (process.port, process.token());
        let input = json!({ "name": ACCOUNT_NAME, "type": "checking" }).to_string();
        let answer = process.send(&format!(
            "POST /api/accounts HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             Origin: http://127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{input}",
            input.len()
        ));
        let (_, body) = answer.split_once("\r\n\r\n").unwrap();
        let account: Value = serde_json::from_str(body.lines().next().unwrap()).unwrap();
        Private {
            process,
            folder,
            temporary,
            account: account["id"].as_str().unwrap().to_string(),
        }
    }

    fn send(&self, route: &str, file: &[u8], mapping: &str) -> (u16, String) {
        let parts = [
            ("account_id", self.account.as_bytes()),
            ("file", file),
            ("mapping", mapping.as_bytes()),
        ];
        self.process.post_statement(route, &parts)
    }

    /// Previews and imports as proposed; returns the two answers.
    fn import(&self, file: &[u8]) -> [String; 2] {
        let (status, preview) = self.send(PREVIEW, file, "");
        assert_eq!(status, 200);
        let answer: Value = serde_json::from_str(&preview).unwrap();
        let (status, result) = self.send(IMPORT, file, &answer["proposed_mapping"].to_string());
        assert_eq!(status, 201);
        [preview, result]
    }

    /// Stops the process; what it wrote, and the two folders.
    fn stop(self) -> (Output, TempDir, TempDir) {
        (self.process.stop("INT"), self.folder, self.temporary)
    }
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort_unstable();
    names
}

fn contains(content: &[u8], text: &str) -> bool {
    content
        .windows(text.len())
        .any(|window| window == text.as_bytes())
}

fn assert_not_written(output: &Output, secrets: &[&str]) {
    for stream in [&output.stdout, &output.stderr] {
        for secret in secrets {
            assert!(!contains(stream, secret), "{secret:?} was written");
        }
    }
    assert!(output.stderr.is_empty());
}

// S-001/AC-11
#[test]
fn s001_ac11_no_copy_of_the_file_is_left_and_the_log_tells_nothing_of_it() {
    let app = Private::start();
    let before = names_in(app.folder.path());
    assert!(names_in(app.temporary.path()).is_empty());

    let file = Statement::checking()
        .movement("05-03-2026", "MARCADOR DA LOJA", -4_321_987)
        .exported();
    app.import(&file);
    assert_eq!(names_in(app.folder.path()), before);
    assert!(names_in(app.temporary.path()).is_empty());

    let (output, folder, temporary) = app.stop();
    assert!(names_in(temporary.path()).is_empty());
    for name in names_in(folder.path()) {
        let content = std::fs::read(folder.path().join(&name)).unwrap();
        assert!(!contains(&content, "Descrição;Montante"), "{name}");
        assert!(!content.windows(file.len()).any(|part| part == file));
    }
    assert_not_written(
        &output,
        &[
            "MARCADOR",
            "marcador",
            "43219.87",
            "4321987",
            "segredo",
            "Montante",
            "2026-03-05",
            "05-03-2026",
        ],
    );
}

// S-001/AC-14
#[test]
fn s001_ac14_the_account_data_and_the_balances_stay_in_the_file() {
    let statement = Statement::checking()
        .with_account_number(ACCOUNT_NUMBER)
        .movement("05-03-2026", "LOJA", -100)
        .movement("04-03-2026", "ORDENADO", 5_000);
    let text = statement.text();
    assert!(text.contains(ACCOUNT_NUMBER));
    let newest_balance = 76_543_210_i64;
    let row_balances = [newest_balance, newest_balance + 100].map(amount_text);
    for balance in &row_balances {
        assert!(text.contains(balance.as_str()), "the file has the balance");
    }

    let app = Private::start();
    let file = statement.bytes(TextEncoding::Utf16Le);
    let mut answers = app.import(&file).to_vec();
    let answer: Value = serde_json::from_str(&answers[0]).unwrap();
    let interpreted = answer["interpreted_rows"].to_string();
    for wrong in ["not json", r#"{"header_row":3}"#] {
        answers.push(app.send(PREVIEW, &file, wrong).1);
    }
    // The line with the account number as the header.
    let mut on_account_data = answer["proposed_mapping"].clone();
    on_account_data["header_row"] = json!(3);
    let (status, refused) = app.send(PREVIEW, &file, &on_account_data.to_string());
    assert_eq!(status, 422);
    answers.push(refused);

    let (output, folder, _temporary) = app.stop();
    let store = std::fs::read(folder.path().join("bank-classifier.sqlite")).unwrap();
    assert!(
        contains(&store, "ORDENADO"),
        "the search finds what is there"
    );
    let above = [
        ACCOUNT_NUMBER,
        FOOTER,
        "Saldo inicial",
        "Saldos e movimentos",
    ];
    for secret in above.into_iter().chain(BALANCES_ABOVE) {
        for answer in &answers {
            assert!(!answer.contains(secret), "{secret:?} was shown");
        }
        assert!(!contains(&store, secret), "{secret:?} was stored");
        assert_not_written(&output, &[secret]);
    }
    for balance in &row_balances {
        let cents: i64 = balance.replace('.', "").parse().unwrap();
        assert!(!interpreted.contains(&cents.to_string()));
        assert!(!contains(&store, balance));
        let as_integer = u32::try_from(cents).unwrap().to_be_bytes();
        assert!(!store.windows(4).any(|bytes| bytes == as_integer));
        assert_not_written(&output, &[balance, &cents.to_string()]);
    }
}

// SP-003/TC-2
#[test]
fn sp003_tc2_the_log_has_only_identifiers_counts_and_codes() {
    let app = Private::start();
    let valid = Statement::checking()
        .movement("05-03-2026", "MARCADOR UM", -4_321_987)
        .exported();
    let with_rejected = Statement::checking()
        .movement("05-03-2026", "MARCADOR DOIS", -100)
        .line("MARCADOR TRES;x;MARCADOR QUATRO;MARCADOR CINCO;;")
        .exported();
    app.import(&valid);
    app.import(&with_rejected);
    assert_eq!(app.send(PREVIEW, b"MARCADOR SEIS", "").0, 422);
    assert_eq!(app.send(PREVIEW, b"\0MARCADOR", "").0, 422);
    assert_eq!(app.send(IMPORT, &valid, "{\"MARCADOR\":1}").0, 422);
    assert_eq!(app.send(IMPORT, &valid, "MARCADOR").0, 422);
    let unknown = [("account_id", &b"MARCADOR"[..]), ("file", &valid[..])];
    assert_eq!(app.process.post_statement(IMPORT, &unknown).0, 404);

    let account = app.account.clone();
    let (output, _folder, _temporary) = app.stop();
    assert_not_written(
        &output,
        &[
            "MARCADOR",
            "marcador",
            "43219",
            "4321987",
            "segredo",
            "lançamento",
            "header_row",
            "expected",
            "column",
        ],
    );
    let lines: Vec<_> = logged(&output.stdout)
        .into_iter()
        .filter(|line| line["event"].as_str().unwrap().starts_with("import_"))
        .map(|mut line| {
            let line = line.as_object_mut().unwrap();
            assert!(line.remove("duration_ms").unwrap().is_u64());
            if let Some(id) = line.remove("import_id") {
                assert_eq!(id.as_str().unwrap().len(), 36);
            }
            Value::Object(line.clone())
        })
        .collect();
    let previewed = |rows: u32| {
        json!({ "event": "import_previewed", "account_id": account,
                "row_count": rows, "ignored_line_count": 12 })
    };
    let stored = |rejected: u32| {
        json!({ "event": "import_stored", "account_id": account, "added_count": 1,
                "skipped_count": 0, "rejected_count": rejected })
    };
    let refused =
        |cause: &str| json!({ "event": "import_refused", "account_id": account, "cause": cause });
    assert_eq!(
        lines,
        [
            previewed(1),
            stored(0),
            previewed(2),
            stored(1),
            refused("table_not_found"),
            refused("file_not_text"),
            refused("mapping_invalid"),
            refused("mapping_invalid"),
            json!({ "event": "import_refused", "cause": "not_found" }),
        ]
    );
}
