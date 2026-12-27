//! SP-020, Behavior 1 to 3: the accounts whose statement ends before that of
//! the others, in the summary and in the evolution. Invented movements,
//! written straight to the store.

use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::process::{data_folder, RunningProcess};
use crate::report_model::{month_text, Ledger, Movement};
use crate::sp001_protection::Running;
use crate::sp003_import::body;
use crate::sp004_contract::SUMMARY;
use crate::sp010_contract::import_address;
use crate::sp019_contract::EVOLUTION;

/// Positions in `Ledger::accounts`.
pub const CHECKING: usize = 0;
pub const SECOND: usize = 1;
pub const CARD: usize = 2;

/// Positions in `report_model::CATEGORIES`, and a place of each.
pub const SHOPPING: (usize, usize) = (1, 11);
pub const BILL: (usize, usize) = (6, 23);

/// Account, date and what it is.
pub type Row<'a> = (usize, &'a str, (usize, usize), i64);

pub fn bought(account: usize, date: &str) -> Row<'_> {
    (account, date, SHOPPING, -1_000)
}

/// Left the checking account, without its other side on a card.
pub fn paid(date: &str) -> Row<'_> {
    (CHECKING, date, BILL, -5_000)
}

pub struct Reports {
    pub running: Running,
    pub ledger: Ledger,
}

impl Reports {
    pub async fn with(rows: &[Row<'_>]) -> Self {
        let running = Running::start();
        let movement = |(number, row): (usize, &Row<'_>)| Movement {
            id: format!("00000000-0000-4000-8000-{number:012}"),
            account: row.0,
            month: row.1[..7].to_string(),
            day: row.1[8..].parse().unwrap(),
            cents: row.3,
            category: row.2 .0,
            place: row.2 .1,
        };
        let movements = rows.iter().enumerate().map(movement).collect();
        let ledger = Ledger::write(&running, movements).await;
        let reports = Reports { running, ledger };
        // Each brought on the day of its last movement.
        reports
            .store()
            .execute_batch(
                "UPDATE imports SET imported_at =
                     (SELECT max(movement_date) FROM transactions
                      WHERE import_id = imports.id) || 'T12:00:00Z'
                 WHERE id IN (SELECT import_id FROM transactions)",
            )
            .unwrap();
        reports
    }

    /// Imports the file of an account again on this day, with nothing new.
    pub fn bring_again(&self, account: usize, day: &str) {
        self.store()
            .execute(
                "INSERT INTO imports
                 SELECT ?1, owner_id, id, 'b.csv', ?2, 0, 1, 0 FROM accounts WHERE id = ?3",
                [
                    &format!("{account} {day}"),
                    &format!("{day}T12:00:00Z"),
                    &self.ledger.accounts[account],
                ],
            )
            .unwrap();
    }

    pub fn make_a_card(&self, account: usize) {
        self.store()
            .execute(
                "UPDATE accounts SET type = 'credit_card' WHERE id = ?1",
                [&self.ledger.accounts[account]],
            )
            .unwrap();
    }

    async fn before_card(&self, query: &str) -> Vec<String> {
        let evolution = self.get(&format!("{EVOLUTION}?{query}")).await;
        let months = evolution["months_before_card"].as_array().unwrap().iter();
        months.map(|one| one.as_str().unwrap().into()).collect()
    }

    pub async fn get(&self, address: &str) -> Value {
        let answer = self.running.get(address).await;
        answer.assert_status_ok();
        body(&answer)
    }

    /// The same in the two reports; of a range, `from=…&to=…`.
    pub async fn behind(&self, query: &str) -> Vec<Value> {
        let [summary, evolution] = [
            self.get(&format!("{SUMMARY}?{query}")).await,
            self.get(&format!("{EVOLUTION}?{query}")).await,
        ];
        assert_eq!(
            summary["accounts_behind"], evolution["accounts_behind"],
            "{query}"
        );
        summary["accounts_behind"].as_array().unwrap().clone()
    }

    /// Which accounts, until when and from which month in doubt.
    pub async fn told(&self, query: &str) -> Vec<(usize, String, String)> {
        let text = |value: &Value| value.as_str().unwrap().to_string();
        let position = |id: &Value| {
            let mut accounts = self.ledger.accounts.iter();
            accounts.position(|one| *id == **one).unwrap()
        };
        let behind = self.behind(query).await;
        behind
            .iter()
            .map(|one| {
                (
                    position(&one["account_id"]),
                    text(&one["last_movement_date"]),
                    text(&one["in_doubt_from"]),
                )
            })
            .collect()
    }

    pub fn store(&self) -> rusqlite::Connection {
        let folder = &self.running.app.data_dir;
        rusqlite::Connection::open(folder.join("bank-classifier.sqlite")).unwrap()
    }
}

pub fn told(account: usize, last: &str, from: &str) -> (usize, String, String) {
    (account, last.into(), from.into())
}

pub const NONE: [(usize, String, String); 0] = [];

/// SP-020/TC-1: a checking account from January to 31 August, with a bill paid
/// each month, and a card from 20 March to 30 May.
fn first_case() -> Vec<Row<'static>> {
    vec![
        bought(CHECKING, "2026-01-02"),
        paid("2026-04-15"),
        paid("2026-05-15"),
        paid("2026-06-15"),
        paid("2026-07-15"),
        paid("2026-08-15"),
        bought(CHECKING, "2026-08-31"),
        bought(CARD, "2026-03-20"),
        bought(CARD, "2026-05-30"),
    ]
}

// SP-020/TC-1 and TC-5 (API side)
#[tokio::test]
async fn sp020_tc1_a_card_that_ends_before_the_checking_account_is_told() {
    let reports = Reports::with(&first_case()).await;
    let expected = json!({
        "account_id": reports.ledger.accounts[CARD], "account_name": "Cartão",
        "account_type": "credit_card", "last_movement_date": "2026-05-30",
        "in_doubt_from": "2026-06",
        // SP-021: 16 days before the checking account ends.
        "unmatched_payment_date": "2026-08-15"
    });
    // Without a range too, and in a range after all of it.
    for query in [
        "",
        "from=2026-01&to=2026-08",
        "from=2026-07&to=2026-07",
        "from=2026-06&to=2026-06",
        "from=2027-01&to=2027-02",
    ] {
        let behind = reports.behind(query).await;
        assert_eq!(behind, std::slice::from_ref(&expected), "{query}");
    }
    for query in ["to=2026-05", "from=2026-04&to=2026-04"] {
        assert_eq!(reports.told(query).await, NONE, "{query}");
    }
    for account in &reports.ledger.accounts {
        let query = format!("account_id={account}");
        assert_eq!(reports.told(&query).await, NONE);
    }
}

// SP-020/TC-2
#[tokio::test]
async fn sp020_tc2_a_card_that_is_no_longer_used_stops_being_told() {
    let card = bought(CARD, "2026-05-30");
    for (last, last_bill, is_told) in [
        // 89 and 90 days after 30 May.
        ("2026-08-27", "2026-06-10", true),
        ("2026-08-28", "2026-06-10", false),
        // The bill 50 and 51 days after.
        ("2026-08-28", "2026-07-19", false),
        ("2026-08-28", "2026-07-20", true),
        ("2027-08-28", "2026-07-20", true),
    ] {
        let reports = Reports::with(&[card, paid(last_bill), bought(CHECKING, last)]).await;
        let expected = match is_told {
            true => vec![told(CARD, "2026-05-30", "2026-06")],
            false => vec![],
        };
        assert_eq!(reports.told("").await, expected, "{last} {last_bill}");
    }

    // A bill with its other side on a card proves nothing.
    let received = (CARD, "2026-07-18", BILL, 5_000);
    let second_card = Reports::with(&[
        card,
        received,
        paid("2026-07-20"),
        bought(CHECKING, "2026-10-30"),
    ])
    .await;
    assert_eq!(second_card.told("").await, NONE);
}

// SP-020/TC-3
#[tokio::test]
async fn sp020_tc3_an_account_stopped_after_seven_days() {
    for (card, checking, expected) in [
        ("2026-05-20", "2026-05-26", vec![]),
        (
            "2026-05-20",
            "2026-05-27",
            vec![told(CARD, "2026-05-20", "2026-05")],
        ),
        (
            "2026-05-20",
            "2026-08-17",
            vec![told(CARD, "2026-05-20", "2026-05")],
        ),
    ] {
        let reports = Reports::with(&[bought(CARD, card), bought(CHECKING, checking)]).await;
        assert_eq!(reports.told("").await, expected, "{card} {checking}");
    }
}

// SP-020/TC-4
#[tokio::test]
async fn sp020_tc4_the_only_checking_account_is_always_told() {
    let stopped = bought(CHECKING, "2026-05-30");
    // 100 days behind the card.
    let only = Reports::with(&[stopped, bought(CARD, "2026-09-07")]).await;
    let expected = [told(CHECKING, "2026-05-30", "2026-06")];
    assert_eq!(only.told("").await, expected);
    assert_eq!(only.behind("").await[0]["account_type"], "checking");
    // One of two, 100 and 30 days behind.
    let given_up = Reports::with(&[stopped, bought(SECOND, "2026-09-07")]).await;
    assert_eq!(given_up.told("").await, NONE);
    let late = Reports::with(&[stopped, bought(SECOND, "2026-06-29")]).await;
    assert_eq!(late.told("").await, expected);
}

// SP-020, "Tests": what is deleted moves the end back, and one owner never
// sees the accounts of another.
#[tokio::test]
async fn sp020_it_follows_a_deletion_and_ignores_another_owner() {
    let reports = Reports::with(&[
        bought(CARD, "2026-05-30"),
        bought(CARD, "2026-04-02"),
        bought(CHECKING, "2026-05-31"),
        bought(SECOND, "2026-06-30"),
    ])
    .await;
    let everyone = [
        told(CARD, "2026-05-30", "2026-06"),
        told(CHECKING, "2026-05-31", "2026-06"),
    ];
    assert_eq!(reports.told("").await, everyone);

    reports
        .store()
        .execute_batch(
            "INSERT INTO accounts VALUES
                 ('x', 'another', 'De outrem', 'de outrem', 'checking', 'now');
             INSERT INTO imports VALUES ('x', 'another', 'x', 'a.csv', 'now', 1, 0, 0);
             INSERT INTO transactions VALUES
                 ('x', 'another', 'x', 'x', 1, '2026-12-31', 'LOJA', 'loja', -1);",
        )
        .unwrap();
    assert_eq!(reports.told("").await, everyone);

    // The card has its last movement in an import of its own.
    reports
        .store()
        .execute_batch(
            "INSERT INTO imports
             SELECT '00000000-0000-4000-8000-0000000000ff', owner_id, account_id, 'b.csv',
                 '2026-01-02T00:00:00Z', 1, 0, 0
             FROM transactions WHERE movement_date = '2026-05-30';
             UPDATE transactions SET import_id = '00000000-0000-4000-8000-0000000000ff'
             WHERE movement_date = '2026-05-30';",
        )
        .unwrap();
    let import = import_address("00000000-0000-4000-8000-0000000000ff");
    reports.running.delete(&import).await.assert_status_ok();
    assert_eq!(
        reports.told("").await,
        [
            told(CARD, "2026-04-02", "2026-04"),
            told(CHECKING, "2026-05-31", "2026-06"),
        ]
    );
}

// QA of cycle 09, finding 2: a file as new as the others', in which nothing
// more happened, lacks nothing; one of long ago does.
#[tokio::test]
async fn sp020_an_account_brought_as_late_as_the_others_is_not_behind() {
    // Both exported on 31 August, 13 days after the last purchase.
    let rows = [bought(CARD, "2026-08-18"), bought(CHECKING, "2026-08-31")];
    let reports = Reports::with(&rows).await;
    let expected = [told(CARD, "2026-08-18", "2026-08")];
    assert_eq!(reports.told("").await, expected);
    reports.bring_again(CARD, "2026-08-30");
    assert_eq!(reports.told("").await, expected);
    reports.bring_again(CARD, "2026-08-31");
    assert_eq!(reports.told("").await, NONE);
    // The others go on, and then it is brought too.
    reports.bring_again(CHECKING, "2026-09-02");
    assert_eq!(reports.told("").await, expected);
    reports.bring_again(CARD, "2026-09-05");
    assert_eq!(reports.told("").await, NONE);

    for (last, is_told) in [("2026-09-22", false), ("2026-09-23", true)] {
        // 35 and 36 days.
        let rows = [bought(CARD, "2026-08-18"), bought(CHECKING, last)];
        let reports = Reports::with(&rows).await;
        reports.bring_again(CARD, "2026-12-01");
        let expected = if is_told { &expected[..] } else { &[] };
        assert_eq!(reports.told("").await, expected, "{last}");
    }
}

// QA of cycle 09, finding 3.
#[tokio::test]
async fn sp020_a_card_that_took_the_place_of_another_marks_nothing() {
    let received = |account, date| (account, date, BILL, 5_000);
    let rows = [
        bought(CHECKING, "2026-01-02"),
        bought(CARD, "2026-01-03"),
        paid("2026-03-15"),
        received(CARD, "2026-03-14"),
        bought(CARD, "2026-06-28"),
        // The new one.
        bought(SECOND, "2026-07-10"),
        bought(SECOND, "2026-08-31"),
        bought(CHECKING, "2026-08-31"),
    ];
    let query = "from=2026-01&to=2026-08";
    let with_two = |rows: Vec<Row<'static>>| async move {
        let reports = Reports::with(&rows).await;
        reports.make_a_card(SECOND);
        reports
    };
    let replaced = with_two(rows.to_vec()).await;
    assert_eq!(replaced.before_card(query).await, [""; 0]);

    // At any distance, 46 and 80 days, the card before is not behind.
    for last in ["2026-08-13", "2026-09-16"] {
        let mut later = rows.to_vec();
        later.push(bought(CHECKING, last));
        later.push(bought(SECOND, last));
        assert_eq!(with_two(later).await.told("").await, NONE, "{last}");
    }

    // A bill of 25 April that no card has: of purchases from March on.
    let mut missing = rows.to_vec();
    missing.push(paid("2026-04-25"));
    let missing = with_two(missing).await;
    let marked = ["2026-03", "2026-04"];
    assert_eq!(missing.before_card(query).await, marked);
    assert_eq!(
        missing.before_card("from=2026-04&to=2026-05").await,
        marked[1..]
    );

    // The other side of the newest one can still come, 14 days before the last
    // movement of the cards; not 15 days before.
    for (day, marked) in [
        ("2026-08-17", &[][..]),
        ("2026-08-16", &["2026-06", "2026-07"]),
    ] {
        let mut newest = rows.to_vec();
        newest.push(paid(day));
        let newest = with_two(newest).await;
        assert_eq!(newest.before_card(query).await, marked, "{day}");
    }
    for account in &missing.ledger.accounts {
        let of_one = format!("{query}&account_id={account}");
        assert_eq!(missing.before_card(&of_one).await, [""; 0]);
    }
}

// QA of cycle 09, finding 3: another card that began about when this one
// stopped took its place, unless a bill is left that could be of this one.
#[tokio::test]
async fn sp020_a_replaced_card_is_not_behind_and_a_forgotten_one_is() {
    let expected = [told(CARD, "2026-06-28", "2026-07")];
    // Begins 35 and 36 days before and after 28 June; both go on together.
    for (first, is_replaced) in [
        ("2026-05-23", false),
        ("2026-05-24", true),
        ("2026-06-28", true),
        ("2026-08-02", true),
        ("2026-08-03", false),
        ("2026-01-05", false),
    ] {
        for (bill, tells) in [
            (None, false),
            (Some("2026-06-28"), false),
            (Some("2026-06-29"), true),
            // Its other side can still come.
            (Some("2026-08-17"), false),
        ] {
            let mut rows = vec![
                bought(CARD, "2026-01-03"),
                bought(CARD, "2026-06-28"),
                bought(SECOND, first),
                bought(SECOND, "2026-08-31"),
                bought(CHECKING, "2026-08-31"),
            ];
            rows.extend(bill.map(paid));
            let reports = Reports::with(&rows).await;
            reports.make_a_card(SECOND);
            let expected = match is_replaced && !tells {
                true => &[][..],
                false => &expected[..],
            };
            assert_eq!(reports.told("").await, expected, "{first} {bill:?}");
        }
    }
    // One that did not go on after it took no place: it was the one replaced.
    let rows = [
        bought(CARD, "2026-06-28"),
        bought(SECOND, "2026-06-10"),
        bought(CHECKING, "2026-08-31"),
    ];
    let reports = Reports::with(&rows).await;
    reports.make_a_card(SECOND);
    assert_eq!(reports.told("").await, expected);
}

// SP-020/TC-7 (API side): with one card, whatever was paid.
#[tokio::test]
async fn sp020_tc7_the_months_before_the_only_card() {
    for (first, marked) in [
        ("2026-03-20", &["2026-01", "2026-02", "2026-03"][..]),
        ("2026-03-08", &["2026-01", "2026-02", "2026-03"]),
        ("2026-03-07", &["2026-01", "2026-02"]),
    ] {
        let rows = [
            bought(CHECKING, "2026-01-02"),
            bought(CARD, first),
            bought(CARD, "2026-04-30"),
            bought(CHECKING, "2026-04-30"),
        ];
        let reports = Reports::with(&rows).await;
        assert_eq!(reports.before_card("").await, marked, "{first}");
        // The range ends before it begins.
        let before = reports.before_card("from=2026-01&to=2026-02").await;
        assert_eq!(before, marked[..2], "{first}");
    }
}

/// A stopped store as another process sees it.
pub fn copied(reports: &Reports) -> tempfile::TempDir {
    let folder = data_folder();
    let name = "bank-classifier.sqlite";
    let file = reports.running.app.data_dir.join(name);
    std::fs::copy(file, folder.path().join(name)).unwrap();
    folder
}

// SP-020, Behavior 3: the names are not logged.
#[cfg(unix)]
#[tokio::test]
async fn sp020_no_name_is_logged() {
    let folder = copied(&Reports::with(&first_case()).await);
    let process = RunningProcess::start(folder.path());
    for address in [SUMMARY, EVOLUTION] {
        let (status, told) = process.send_json("GET", address, &Value::Null);
        assert_eq!(status, 200);
        assert_eq!(told["accounts_behind"][0]["account_name"], "Cartão");
    }
    let output = process.stop("INT");
    assert!(output.stderr.is_empty());
    assert!(crate::process::logged(&output.stdout).len() > 2);
    let written = String::from_utf8(output.stdout).unwrap().to_lowercase();
    for secret in ["cart", "conta", "2026-05-30", "2026-06"] {
        assert!(!written.contains(secret), "{secret} was logged");
    }
}

/// SP-020/TC-10: measured and printed, with a limit that only a mistake meets.
/// `cargo test --release --test business sp020_tc10 -- --nocapture`
#[tokio::test]
async fn sp020_tc10_times_with_four_accounts() {
    let running = Running::start();
    let ledger = Ledger::random(&running, 11, 20_000, 60).await;
    let reports = Reports { running, ledger };
    reports
        .store()
        .execute_batch(
            "INSERT INTO accounts
             SELECT 'second-card', owner_id, 'Cartão 2', 'cartao 2', type, created_at
             FROM accounts WHERE type = 'credit_card';
             UPDATE transactions SET account_id = 'second-card'
             WHERE row_number % 2 = 0
                 AND account_id = (SELECT id FROM accounts WHERE name = 'Cartão');
             DELETE FROM transactions WHERE account_id = 'second-card'
                 AND movement_date > '2025-01-31';",
        )
        .unwrap();
    let folder = copied(&reports);
    let process = RunningProcess::start(folder.path());
    let all = format!("{EVOLUTION}?from={}&to={}", month_text(0), month_text(59));
    for (name, address) in [("summary", SUMMARY), ("evolution of 60 months", &all)] {
        let started = Instant::now();
        let (status, told) = process.send_json("GET", address, &Value::Null);
        let taken = started.elapsed();
        assert_eq!(status, 200, "{name}");
        // Its bills go on being paid.
        assert_eq!(told["accounts_behind"][0]["account_id"], "second-card");
        println!("{name}, 20000 movements in four accounts: {taken:?} (target 2 s)");
        assert!(taken < Duration::from_secs(30), "{name}: {taken:?}");
    }
}
